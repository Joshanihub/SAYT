[CmdletBinding()]
param(
    [string]$ApplicationPath,
    [string]$OutputRoot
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

if (-not $ApplicationPath) {
    $ApplicationPath = Join-Path $repositoryRoot 'target\release\sayt-desktop.exe'
}
$ApplicationPath = [System.IO.Path]::GetFullPath($ApplicationPath)
if (-not (Test-Path -LiteralPath $ApplicationPath -PathType Leaf)) {
    throw "Release executable was not found: $ApplicationPath"
}

if (-not $OutputRoot) {
    $OutputRoot = Join-Path $env:LOCALAPPDATA 'SAYT\releases'
}
$OutputRoot = [System.IO.Path]::GetFullPath($OutputRoot)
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

    [System.IO.Directory]::CreateDirectory($stagingPath) | Out-Null
    $ownsStagingDirectory = $true
    $packagedExecutablePath = Join-Path $stagingPath 'SAYT.exe'
    Copy-Item -LiteralPath $ApplicationPath -Destination $packagedExecutablePath
    $applicationSha256 = Get-SaytSha256 -Path $packagedExecutablePath

    $fixturePath = Join-Path $stagingPath 'sample-audio'
    $logsPath = Join-Path $stagingPath 'build-logs'
    [System.IO.Directory]::CreateDirectory($fixturePath) | Out-Null
    [System.IO.Directory]::CreateDirectory($logsPath) | Out-Null
    $pythonLauncher = Get-Command py -ErrorAction Stop
    $fixtureGenerator = Join-Path $repositoryRoot 'tools\audio-validation\generate_fixtures.py'
    $fixtureVerifier = Join-Path $repositoryRoot 'tools\audio-validation\verify_fixtures.py'

    $generatorOutput = & $pythonLauncher.Source -3 $fixtureGenerator --output-dir $fixturePath 2>&1
    $generatorExitCode = $LASTEXITCODE
    $generatorOutput | Out-File -LiteralPath (Join-Path $logsPath 'fixture-generation.txt') -Encoding utf8
    if ($generatorExitCode -ne 0) {
        throw "Sample fixture generation failed with exit code $generatorExitCode. See build-logs\fixture-generation.txt."
    }

    $verifierOutput = & $pythonLauncher.Source -3 $fixtureVerifier --input-dir $fixturePath 2>&1
    $verifierExitCode = $LASTEXITCODE
    $verifierOutput | Out-File -LiteralPath (Join-Path $logsPath 'fixture-verification.txt') -Encoding utf8
    if ($verifierExitCode -ne 0) {
        throw "Sample fixture verification failed with exit code $verifierExitCode. See build-logs\fixture-verification.txt."
    }
    $verificationResult = ($verifierOutput | ForEach-Object { $_.ToString() } | Where-Object { $_ -like 'Result: *' } | Select-Object -Last 1)
    if ($verificationResult -ne 'Result: ALL CHECKS PASSED') {
        throw 'Sample fixture verifier did not report ALL CHECKS PASSED.'
    }

    $manifestPath = Join-Path $fixturePath 'manifest.json'
    $fixtureManifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    $licensesSource = Join-Path $repositoryRoot 'apps\desktop\dist\licenses'
    if (-not (Test-Path -LiteralPath $licensesSource -PathType Container)) {
        throw "Bundled font/icon notices are missing from the production frontend build: $licensesSource"
    }
    Copy-Item -LiteralPath $licensesSource -Destination (Join-Path $stagingPath 'licenses') -Recurse

    $rustVersion = (& rustc --version).Trim()
    if ($LASTEXITCODE -ne 0) {
        throw 'Unable to record the Rust compiler version used for the release build.'
    }
    $rustHost = (& rustc -vV | Where-Object { $_ -like 'host: *' } | Select-Object -First 1) -replace '^host: ', ''
    $packageFiles = @(Get-ChildItem -LiteralPath $stagingPath -File -Recurse)
    $buildInfo = [ordered]@{
        product = 'SAYT private Windows alpha'
        applicationVersion = $version
        tauriIdentifier = $alphaConfig.identifier
        tauriBaseConfigPath = $configPath
        tauriAlphaConfigPath = $alphaConfigPath
        packageType = 'portable-windows-x64-zip'
        gitHeadSha = $provenance.gitHeadSha
        applicationSourceTreeHash = $provenance.applicationSourceTreeHash
        workingTreeDirty = $provenance.workingTreeDirty
        dirtyBuildInputPaths = @($provenance.dirtyBuildInputPaths)
        rustCompiler = $rustVersion
        rustHostTarget = $rustHost
        nodeVersion = (& node --version).Trim()
        pnpmVersion = (& corepack pnpm --version).Trim()
        executableSha256 = $applicationSha256
        fixtureGeneratorVersion = $fixtureManifest.generator_version
        fixtureManifestSha256 = Get-SaytSha256 -Path $manifestPath
        fixturesVerified = $verificationResult -replace '^Result: ', ''
        sourceExecutablePath = $ApplicationPath
        packageCreatedAtUtc = [DateTime]::UtcNow.ToString('o')
        packagedFileCountBeforeBuildInfo = $packageFiles.Count
    }
    $buildInfoJson = $buildInfo | ConvertTo-Json -Depth 8
    $stagedBuildInfoPath = Join-Path $stagingPath 'BUILD-INFO.json'
    Set-Content -LiteralPath $stagedBuildInfoPath -Value $buildInfoJson -Encoding utf8

    $sourceBuildInfoPath = Join-Path (Split-Path -Parent $ApplicationPath) 'BUILD-INFO.json'
    if (Test-Path -LiteralPath $sourceBuildInfoPath -PathType Leaf) {
        $existingBuildInfo = Get-Content -LiteralPath $sourceBuildInfoPath -Raw | ConvertFrom-Json
        if ($existingBuildInfo.gitHeadSha -ne $buildInfo.gitHeadSha -or
            $existingBuildInfo.applicationSourceTreeHash -ne $buildInfo.applicationSourceTreeHash -or
            $existingBuildInfo.executableSha256 -ne $buildInfo.executableSha256) {
            throw "An existing BUILD-INFO.json beside the release executable does not match this build: $sourceBuildInfoPath"
        }
    }
    else {
        Set-Content -LiteralPath $sourceBuildInfoPath -Value $buildInfoJson -Encoding utf8
    }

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
Local library/catalog, supported PCM WAV deck loading, two-deck transport and mixing controls, output-device selection, hot cues/manual loops, local preparation annotations, DJ workspace, and a Studio shell connected to M1 master controls.

NOT AVAILABLE OR NOT ACCEPTED
Streaming, accounts/cloud sync, recording, plugins, controller support, mobile, and a professional multitrack project/routing engine are unavailable. Physical audio quality, latency/dropouts, device-loss recovery, gig safety, exact viewport acceptance, M1 acceptance, and production readiness are not established by this package.

FILES AND DATA
The portable app does not install Start Menu shortcuts. Removing this package does not remove your local catalog or cues. This private alpha stores its catalog, cues, and WebView profile under %LOCALAPPDATA%\org.sayt.desktop.alpha; catalog and cue subfolders are music-library-v1 and hot-cues-v1. Review this folder in File Explorer before removing alpha data. No personal music folder is scanned unless you explicitly choose it inside SAYT.

BUILD IDENTITY
BUILD-INFO.json records exact Git/source, toolchain, fixture, and executable hashes. The .sha256 file beside the ZIP records the package checksum. Font and icon notices are in licenses\. SAYT's project license remains undecided; do not redistribute this private alpha.
"@
    Set-Content -LiteralPath (Join-Path $stagingPath 'README.txt') -Value $packageReadme -Encoding utf8

    $packageTests = [ordered]@{}
    foreach ($file in (Get-ChildItem -LiteralPath $stagingPath -File -Recurse)) {
        $relativePath = $file.FullName.Substring($stagingPath.Length).TrimStart('\').Replace('\', '/')
        $packageTests[$relativePath] = Get-SaytSha256 -Path $file.FullName
    }
    $packageTests | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $stagingPath 'PACKAGE-MANIFEST.json') -Encoding utf8

    if (Test-Path -LiteralPath $archivePartialPath) {
        throw "Refusing to overwrite an existing temporary archive: $archivePartialPath"
    }
    $ownsArchivePartial = $true
    Compress-Archive -Path (Join-Path $stagingPath '*') -DestinationPath $archivePartialPath -CompressionLevel Optimal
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
