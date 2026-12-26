[CmdletBinding()]
param(
    [string]$OutputRoot,
    [string]$CargoTargetRoot
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repositoryRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
. (Join-Path $PSScriptRoot 'build_provenance.ps1')

$configPath = Join-Path $repositoryRoot 'apps\desktop\src-tauri\tauri.conf.json'
$config = Get-Content -LiteralPath $configPath -Raw | ConvertFrom-Json
$alphaConfigPath = Join-Path $repositoryRoot 'apps\desktop\src-tauri\tauri.alpha.conf.json'
$alphaConfig = Get-Content -LiteralPath $alphaConfigPath -Raw | ConvertFrom-Json
$version = [string]$config.version
if ($version -notmatch '^\d+\.\d+\.\d+$') {
    throw "Tauri application version is not a stable semantic version: $version"
}
if ($alphaConfig.identifier -ne 'org.sayt.desktop.alpha') {
    throw "Private alpha Tauri identity must stay isolated as org.sayt.desktop.alpha; received '$($alphaConfig.identifier)'."
}

if (-not $OutputRoot) {
    $OutputRoot = Join-Path $env:LOCALAPPDATA 'SAYT\releases'
}
$OutputRoot = [System.IO.Path]::GetFullPath($OutputRoot)

$buildMutexName = 'Local\org.sayt.desktop.alpha.package-build'
$buildLockWaitMilliseconds = 0
$buildMutex = [System.Threading.Mutex]::new($false, $buildMutexName)
$ownsBuildMutex = $false
try {
    try {
        $ownsBuildMutex = $buildMutex.WaitOne($buildLockWaitMilliseconds)
    }
    catch [System.Threading.AbandonedMutexException] {
        $ownsBuildMutex = $true
    }
    if (-not $ownsBuildMutex) {
        throw 'Another Windows alpha package build is running in this Windows user session. Wait for it to finish, then retry.'
    }

    $nodeVersionPinPath = Join-Path $repositoryRoot '.node-version'
    if (-not (Test-Path -LiteralPath $nodeVersionPinPath -PathType Leaf)) {
        throw 'The repository .node-version pin is missing; refusing to package without a reproducible Node.js version.'
    }
    $expectedNodeVersion = (Get-Content -LiteralPath $nodeVersionPinPath -Raw).Trim()
    if ($expectedNodeVersion -notmatch '^\d+\.\d+\.\d+$') {
        throw "The repository .node-version pin is not an exact semantic version: '$expectedNodeVersion'."
    }

    $nodeVersionOutput = & node --version
    $nodeVersionExitCode = $LASTEXITCODE
    Assert-SaytProcessExitCode -ProcessName 'Node.js version check' -ExitCode $nodeVersionExitCode
    $actualNodeVersion = ($nodeVersionOutput | Out-String).Trim()
    if ($actualNodeVersion.StartsWith('v')) {
        $actualNodeVersion = $actualNodeVersion.Substring(1)
    }
    if ($actualNodeVersion -ne $expectedNodeVersion) {
        throw "Node.js version mismatch. Repository .node-version pins '$expectedNodeVersion', but PATH selected '$actualNodeVersion'. Refusing to package."
    }

    [System.IO.Directory]::CreateDirectory($OutputRoot) | Out-Null
    $provenance = Get-SaytApplicationProvenance -RepositoryRoot $repositoryRoot
    if (@($provenance.dirtyBuildInputPaths).Count -gt 0) {
        throw "Refusing to package with dirty application build inputs: $(@($provenance.dirtyBuildInputPaths) -join ', ')"
    }

    $commitShortSha = $provenance.gitHeadSha.Substring(0, 12)
    $packageName = "SAYT-Windows-Alpha-$version-$commitShortSha"
    $packagePath = Join-Path $OutputRoot $packageName
    $archivePath = Join-Path $OutputRoot ($packageName + '.zip')
    $checksumPath = $archivePath + '.sha256'
    $reservationPath = Join-Path $OutputRoot ('.' + $packageName + '.reserve')
    $reservationStream = $null
    $stagingPath = Join-Path $OutputRoot ('.' + $packageName + '-' + [guid]::NewGuid().ToString('N') + '.partial')
    $archivePartialPath = $stagingPath + '.zip'
    $packageMoved = $false
    $archiveMoved = $false
    $ownsReservation = $false
    $ownsStagingDirectory = $false
    $ownsArchivePartial = $false
    $buildTargetRoot = if ([string]::IsNullOrWhiteSpace($CargoTargetRoot)) {
        Join-Path $repositoryRoot 'target\windows-alpha'
    }
    else {
        [System.IO.Path]::GetFullPath($CargoTargetRoot)
    }
    $applicationPath = Join-Path $buildTargetRoot 'release\sayt-desktop.exe'
    $frontendDist = Join-Path $buildTargetRoot 'frontend-dist'
}
catch {
    if ($ownsBuildMutex) { $buildMutex.ReleaseMutex() }
    $buildMutex.Dispose()
    throw
}

try {
    $reservationStream = [System.IO.File]::Open(
        $reservationPath,
        [System.IO.FileMode]::CreateNew,
        [System.IO.FileAccess]::Write,
        [System.IO.FileShare]::None
    )
    $ownsReservation = $true
    $reservationStream.Dispose()
    $reservationStream = $null

    foreach ($reservedPath in @($packagePath, $archivePath, $checksumPath)) {
        if (Test-Path -LiteralPath $reservedPath) {
            throw "Refusing to overwrite an existing alpha package artifact: $reservedPath"
        }
    }
    if (Test-Path -LiteralPath $archivePartialPath) {
        throw "Refusing to overwrite an existing temporary archive: $archivePartialPath"
    }
    if (Test-Path -LiteralPath $stagingPath) {
        throw "Refusing to reuse an existing staging directory: $stagingPath"
    }

    $previousCargoTargetDir = $env:CARGO_TARGET_DIR
    $env:CARGO_TARGET_DIR = $buildTargetRoot
    Push-Location (Join-Path $repositoryRoot 'apps\desktop')
    try {
        & corepack pnpm typecheck
        $typecheckExitCode = $LASTEXITCODE
        if ($typecheckExitCode -ne 0) {
            throw "Frontend typecheck failed with exit code $typecheckExitCode."
        }
        & corepack pnpm tauri build --no-bundle --config src-tauri/tauri.alpha.conf.json
        $buildExitCode = $LASTEXITCODE
    }
    finally {
        Pop-Location
        $env:CARGO_TARGET_DIR = $previousCargoTargetDir
    }
    if ($buildExitCode -ne 0) {
        throw "Isolated Windows alpha release build failed with exit code $buildExitCode."
    }
    if (-not (Test-Path -LiteralPath $applicationPath -PathType Leaf)) {
        throw "Isolated alpha build completed without producing the expected executable: $applicationPath"
    }
    if (-not (Test-Path -LiteralPath $frontendDist -PathType Container)) {
        throw "Tauri build did not produce the frontend artifact directory: $frontendDist"
    }
    $frontendArtifactTreeHash = Get-SaytDirectoryTreeHash -DirectoryPath $frontendDist
    $provenanceAfterBuild = Get-SaytApplicationProvenance -RepositoryRoot $repositoryRoot
    $initialDirtyInputs = @($provenance.dirtyBuildInputPaths) -join "`n"
    $finalDirtyInputs = @($provenanceAfterBuild.dirtyBuildInputPaths) -join "`n"
    if ($provenanceAfterBuild.gitHeadSha -ne $provenance.gitHeadSha -or
        $provenanceAfterBuild.applicationSourceTreeHash -ne $provenance.applicationSourceTreeHash -or
        $finalDirtyInputs -ne $initialDirtyInputs -or
        $finalDirtyInputs.Length -gt 0) {
        throw 'Application build inputs or Git HEAD changed during the release build; refusing to attribute the executable to a different source state.'
    }
    $provenance = $provenanceAfterBuild

    New-SaytExclusiveDirectory -DirectoryPath $stagingPath | Out-Null
    $ownsStagingDirectory = $true
    $packagedExecutablePath = Join-Path $stagingPath 'SAYT.exe'
    Copy-Item -LiteralPath $applicationPath -Destination $packagedExecutablePath
    $applicationSha256 = Get-SaytSha256 -Path $packagedExecutablePath

    $fixturePath = Join-Path $stagingPath 'sample-audio'
    [System.IO.Directory]::CreateDirectory($fixturePath) | Out-Null
    $pythonLauncher = Get-Command py -ErrorAction Stop
    $fixtureGenerator = Join-Path $repositoryRoot 'tools\audio-validation\generate_fixtures.py'
    $fixtureVerifier = Join-Path $repositoryRoot 'tools\audio-validation\verify_fixtures.py'

    $generatorOutput = & $pythonLauncher.Source -3 $fixtureGenerator --output-dir $fixturePath
    $generatorExitCode = $LASTEXITCODE
    if ($generatorExitCode -ne 0) {
        throw "Sample fixture generation failed with exit code $generatorExitCode."
    }

    $verifierOutput = & $pythonLauncher.Source -3 $fixtureVerifier --input-dir $fixturePath
    $verifierExitCode = $LASTEXITCODE
    if ($verifierExitCode -ne 0) {
        throw "Sample fixture verification failed with exit code $verifierExitCode."
    }
    $verificationResult = ($verifierOutput | ForEach-Object { $_.ToString() } | Where-Object { $_ -like 'Result: *' } | Select-Object -Last 1)
    if ($verificationResult -ne 'Result: ALL CHECKS PASSED') {
        throw 'Sample fixture verifier did not report ALL CHECKS PASSED.'
    }

    $manifestPath = Join-Path $fixturePath 'manifest.json'
    $fixtureManifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    $licensesSource = Join-Path $frontendDist 'licenses'
    if (-not (Test-Path -LiteralPath $licensesSource -PathType Container)) {
        throw "Bundled font/icon notices are missing from the production frontend build: $licensesSource"
    }
    Copy-Item -LiteralPath $licensesSource -Destination (Join-Path $stagingPath 'licenses') -Recurse

    $rustVersion = (& rustc --version).Trim()
    if ($LASTEXITCODE -ne 0) {
        throw 'Unable to record the Rust compiler version used for the release build.'
    }
    $rustHost = (& rustc -vV | Where-Object { $_ -like 'host: *' } | Select-Object -First 1) -replace '^host: ', ''
    if ($rustHost -ne 'x86_64-pc-windows-msvc') {
        throw "The private portable alpha requires the x64 MSVC target; received '$rustHost'."
    }
    $nodeVersion = (& node --version).Trim()
    if ($LASTEXITCODE -ne 0) { throw 'Unable to record the Node.js version used for the release build.' }
    $pnpmVersion = (& corepack pnpm --version).Trim()
    if ($LASTEXITCODE -ne 0) { throw 'Unable to record the pnpm version used for the release build.' }
    $packageFiles = @(Get-ChildItem -LiteralPath $stagingPath -File -Recurse)
    $buildInfo = [ordered]@{
        product = 'SAYT private Windows alpha'
        applicationVersion = $version
        tauriIdentifier = $alphaConfig.identifier
        tauriBaseConfigPath = 'apps/desktop/src-tauri/tauri.conf.json'
        tauriAlphaConfigPath = 'apps/desktop/src-tauri/tauri.alpha.conf.json'
        packageType = 'portable-windows-x64-zip'
        gitHeadSha = $provenance.gitHeadSha
        applicationSourceTreeHash = $provenance.applicationSourceTreeHash
        frontendArtifactTreeHash = $frontendArtifactTreeHash
        workingTreeDirty = $provenance.workingTreeDirty
        dirtyBuildInputPaths = @($provenance.dirtyBuildInputPaths)
        rustCompiler = $rustVersion
        rustHostTarget = $rustHost
        nodeVersion = $nodeVersion
        pnpmVersion = $pnpmVersion
        executableSha256 = $applicationSha256
        fixtureGeneratorVersion = $fixtureManifest.generator_version
        fixtureManifestSha256 = Get-SaytSha256 -Path $manifestPath
        fixturesVerified = $verificationResult -replace '^Result: ', ''
        packageCreatedAtUtc = [DateTime]::UtcNow.ToString('o')
        packagedFileCountBeforeBuildInfo = $packageFiles.Count
    }
    $buildInfoJson = $buildInfo | ConvertTo-Json -Depth 8
    $stagedBuildInfoPath = Join-Path $stagingPath 'BUILD-INFO.json'
    Set-Content -LiteralPath $stagedBuildInfoPath -Value $buildInfoJson -Encoding utf8

    $packageReadme = @"
SAYT PRIVATE WINDOWS ALPHA $version

This is a portable private founder-evaluation build. It is not an installer or public release.

START
1. Keep Windows and audio-device volume low. The sample WAVs contain audible tones.
2. Open SAYT.exe.
3. In SAYT, open Library, choose Import folders, and select this package's sample-audio folder.
4. Load deck_a_440hz.wav into Deck A and deck_b_880hz.wav into Deck B. Both can remain stopped for a software-only check.
5. Deck transport, deck gain/EQ, master level/crossfader, and output-device state are available for evaluation.

SCOPE
Local library/catalog, local playlist export imports (rekordbox XML, Traktor NML, Apple Music/iTunes XML, Spotify data-export JSON, and Google Takeout YouTube Music CSV), local metadata matching, supported PCM WAV deck loading, two-deck transport and mixing controls, output-device selection, hot cues/manual loops, local preparation annotations, DJ workspace, and a Studio shell connected to M1 master controls.

NOT AVAILABLE OR NOT ACCEPTED
Streaming playback, provider accounts/permissions, cloud sync, Tidal imports, Serato crate imports, album/artist collection imports, recording, plugins, controller support, mobile, and a professional multitrack project/routing engine are unavailable. Physical audio quality, latency/dropouts, device-loss recovery, gig safety, exact viewport acceptance, M1 acceptance, and production readiness are not established by this package.

FILES AND DATA
The portable app does not install Start Menu shortcuts. Removing this package does not remove your local catalog or cues. This private alpha stores its catalog, cues, and WebView profile under %LOCALAPPDATA%\org.sayt.desktop.alpha; catalog and cue subfolders are music-library-v1 and hot-cues-v1. Review this folder in File Explorer before removing alpha data. No personal music folder is scanned unless you explicitly choose it inside SAYT.

BUILD IDENTITY
BUILD-INFO.json records exact Git/source and built-frontend hashes, dirty build inputs, toolchain, fixtures, and executable identity. The .sha256 file beside the ZIP records the package checksum. Font and icon notices are in licenses\. SAYT's project license remains undecided; do not redistribute this private alpha.
"@
    Set-Content -LiteralPath (Join-Path $stagingPath 'README.txt') -Value $packageReadme -Encoding utf8

    $packageTests = [ordered]@{}
    foreach ($file in (Get-ChildItem -LiteralPath $stagingPath -File -Recurse)) {
        $relativePath = $file.FullName.Substring($stagingPath.Length).TrimStart('\').Replace('\', '/')
        $packageTests[$relativePath] = Get-SaytSha256 -Path $file.FullName
    }
    $packageTests | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $stagingPath 'PACKAGE-MANIFEST.json') -Encoding utf8

    $archivePartialStream = [System.IO.File]::Open(
        $archivePartialPath,
        [System.IO.FileMode]::CreateNew,
        [System.IO.FileAccess]::ReadWrite,
        [System.IO.FileShare]::None
    )
    $ownsArchivePartial = $true
    Add-Type -AssemblyName System.IO.Compression
    $archiveWriter = $null
    try {
        $archiveWriter = [System.IO.Compression.ZipArchive]::new(
            $archivePartialStream,
            [System.IO.Compression.ZipArchiveMode]::Create,
            $true
        )
        foreach ($file in (Get-ChildItem -LiteralPath $stagingPath -File -Recurse)) {
            $relativePath = $file.FullName.Substring($stagingPath.Length).TrimStart('\').Replace('\', '/')
            $entry = $archiveWriter.CreateEntry($relativePath, [System.IO.Compression.CompressionLevel]::Optimal)
            $entryStream = $entry.Open()
            $sourceStream = [System.IO.File]::OpenRead($file.FullName)
            try { $sourceStream.CopyTo($entryStream) }
            finally {
                $sourceStream.Dispose()
                $entryStream.Dispose()
            }
        }
    }
    finally {
        if ($archiveWriter) { $archiveWriter.Dispose() }
        $archivePartialStream.Dispose()
    }
    if (-not (Test-Path -LiteralPath $archivePartialPath -PathType Leaf)) {
        throw 'Portable ZIP creation did not produce an archive.'
    }

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [System.IO.Compression.ZipFile]::OpenRead($archivePartialPath)
    try {
        foreach ($expectedEntry in $packageTests.Keys) {
            $entry = $archive.GetEntry($expectedEntry)
            if (-not $entry) {
                throw "Portable ZIP is missing package file: $expectedEntry"
            }
            $entryStream = $entry.Open()
            $sha256 = [System.Security.Cryptography.SHA256]::Create()
            try {
                $entryHash = ([System.BitConverter]::ToString($sha256.ComputeHash($entryStream))).Replace('-', '').ToLowerInvariant()
            }
            finally {
                $sha256.Dispose()
                $entryStream.Dispose()
            }
            if ($entryHash -ne $packageTests[$expectedEntry]) {
                throw "Portable ZIP entry hash does not match staged package file: $expectedEntry"
            }
        }
    }
    finally {
        $archive.Dispose()
    }

    if (Test-Path -LiteralPath $packagePath) {
        throw "Refusing to overwrite an existing package directory: $packagePath"
    }
    if (Test-Path -LiteralPath $archivePath) {
        throw "Refusing to overwrite an existing package archive: $archivePath"
    }
    [System.IO.Directory]::Move($stagingPath, $packagePath)
    $packageMoved = $true
    [System.IO.File]::Move($archivePartialPath, $archivePath)
    $archiveMoved = $true
    $archiveSha256 = Get-SaytSha256 -Path $archivePath
    $checksumStream = [System.IO.File]::Open(
        $checksumPath,
        [System.IO.FileMode]::CreateNew,
        [System.IO.FileAccess]::Write,
        [System.IO.FileShare]::None
    )
    try {
        $checksumBytes = [System.Text.Encoding]::ASCII.GetBytes("$archiveSha256  $([System.IO.Path]::GetFileName($archivePath))`n")
        $checksumStream.Write($checksumBytes, 0, $checksumBytes.Length)
        $checksumStream.Flush()
    }
    finally {
        $checksumStream.Dispose()
    }

    Write-Output "Portable directory: $packagePath"
    Write-Output "Portable archive: $archivePath"
    Write-Output "Archive SHA-256: $archiveSha256"
    Write-Output "Executable SHA-256: $applicationSha256"
    Write-Output "Application source tree hash: $($provenance.applicationSourceTreeHash)"
    Write-Output "Fixture manifest SHA-256: $($buildInfo.fixtureManifestSha256)"
}
finally {
    try {
        if ($reservationStream) {
            $reservationStream.Dispose()
        }
        if ($ownsReservation -and (Test-Path -LiteralPath $reservationPath -PathType Leaf)) {
            [System.IO.File]::Delete($reservationPath)
        }
        if ($ownsStagingDirectory -and -not $packageMoved -and (Test-Path -LiteralPath $stagingPath -PathType Container)) {
            Remove-Item -LiteralPath $stagingPath -Recurse -Force
        }
        if ($ownsArchivePartial -and -not $archiveMoved -and (Test-Path -LiteralPath $archivePartialPath -PathType Leaf)) {
            [System.IO.File]::Delete($archivePartialPath)
        }
    }
    finally {
        if ($ownsBuildMutex) { $buildMutex.ReleaseMutex() }
        $buildMutex.Dispose()
    }
}
