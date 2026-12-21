[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$testRepositoryRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..\..')).Path
. (Join-Path $testRepositoryRoot 'tools\audio-validation\build_provenance.ps1')

function Assert-Equal {
    param([object]$Actual, [object]$Expected, [string]$Message)
    if ($Actual -ne $Expected) {
        throw "$Message Expected '$Expected'; received '$Actual'."
    }
}

function Assert-Contains {
    param([object[]]$Values, [string]$Expected, [string]$Message)
    if ($Values -notcontains $Expected) {
        throw "$Message Missing '$Expected'."
    }
}

function Write-TestFile {
    param([string]$Root, [string]$RelativePath, [string]$Contents)
    $path = Join-Path $Root $RelativePath
    $parent = Split-Path -Parent $path
    [System.IO.Directory]::CreateDirectory($parent) | Out-Null
    [System.IO.File]::WriteAllText($path, $Contents, [System.Text.Encoding]::UTF8)
}

$temporaryRoot = Join-Path $env:TEMP ('SAYT-Provenance-Test-' + [guid]::NewGuid().ToString('N'))
$testRepository = Join-Path $temporaryRoot 'repository'
$sessionParent = Join-Path $temporaryRoot 'sessions'
[System.IO.Directory]::CreateDirectory($testRepository) | Out-Null

try {
    Write-TestFile $testRepository 'Cargo.toml' @'
[workspace]
members = ["apps/desktop/src-tauri", "crates/sayt-contract", "crates/sayt-decode", "crates/sayt-dsp"]
resolver = "2"
'@
    Write-TestFile $testRepository 'Cargo.lock' "version = 4`n"
    Write-TestFile $testRepository 'rust-toolchain.toml' "[toolchain]`nchannel = 'stable'`n"
    Write-TestFile $testRepository '.node-version' "24.16.0`n"
    Write-TestFile $testRepository 'package.json' '{"packageManager":"pnpm@12.23.0"}'
    Write-TestFile $testRepository 'pnpm-lock.yaml' "lockfileVersion: '9.0'`n"
    foreach ($crate in @('sayt-contract', 'sayt-decode', 'sayt-dsp')) {
        Write-TestFile $testRepository "crates/$crate/Cargo.toml" "[package]`nname = `"$crate`"`nversion = `"0.1.0`"`nedition = `"2021`"`n"
        Write-TestFile $testRepository "crates/$crate/src/lib.rs" "pub fn build_input() -> u8 { 1 }`n"
    }
    Write-TestFile $testRepository 'apps/desktop/src-tauri/Cargo.toml' "[package]`nname = `"sayt-desktop`"`nversion = `"0.1.0`"`nedition = `"2021`"`n"
    Write-TestFile $testRepository 'apps/desktop/src-tauri/src/main.rs' 'fn main() {}'
    Write-TestFile $testRepository 'apps/desktop/src-tauri/tauri.conf.json' '{"version":"0.1.0"}'
    Write-TestFile $testRepository 'apps/desktop/src-tauri/tauri.alpha.conf.json' '{"identifier":"org.sayt.desktop.alpha"}'
    Write-TestFile $testRepository 'apps/desktop/src-tauri/build.rs' 'fn main() {}'
    Write-TestFile $testRepository 'apps/desktop/package.json' '{"name":"@sayt/desktop","version":"0.1.0"}'
    Write-TestFile $testRepository 'apps/desktop/vite.config.ts' 'export default {}'
    Write-TestFile $testRepository 'apps/desktop/src/App.tsx' 'export const App = () => null;'
    Write-TestFile $testRepository 'docs/notes.md' 'not an application build input'
    Write-TestFile $testRepository '.gitignore' "/target/`n/apps/desktop/node_modules/`n/apps/desktop/dist/`n/apps/desktop/.env.local`n"
    Write-TestFile $testRepository 'apps/desktop/node_modules/ignored.js' 'generated dependency tree'
    Write-TestFile $testRepository 'target/ignored.rs' 'generated build output'

    $failedProcessLogs = Join-Path $temporaryRoot 'failed-process-logs'
    [System.IO.Directory]::CreateDirectory($failedProcessLogs) | Out-Null
    $commandPrompt = (Get-Command cmd.exe -ErrorAction Stop).Source
    $failedChildProcess = Start-Process `
        -FilePath $commandPrompt `
        -ArgumentList @('/d', '/c', 'exit 7') `
        -PassThru `
        -Wait `
        -NoNewWindow `
        -RedirectStandardOutput (Join-Path $failedProcessLogs 'stdout.txt') `
        -RedirectStandardError (Join-Path $failedProcessLogs 'stderr.txt')
    Assert-Equal $failedChildProcess.ExitCode 7 'The child-process failure fixture must exit nonzero.'
    $nonzeroProcessRejected = $false
    try {
        Assert-SaytProcessExitCode -ProcessName 'SAYT test child' -ExitCode $failedChildProcess.ExitCode
    }
    catch [System.InvalidOperationException] {
        $nonzeroProcessRejected = $true
        if ($_.Exception.Message -notlike '*SAYT test child exited with code 7*') {
            throw "Nonzero child-process error was not actionable: $($_.Exception.Message)"
        }
    }
    Assert-Equal $nonzeroProcessRejected $true 'A nonzero child-process exit must be reported as a launcher failure.'
    Assert-SaytProcessExitCode -ProcessName 'SAYT test child' -ExitCode 0

    & git -C $testRepository init --quiet
    if ($LASTEXITCODE -ne 0) { throw 'Could not initialize temporary Git repository.' }
    & git -C $testRepository config user.name 'SAYT Build Provenance Test'
    & git -C $testRepository config user.email 'sayt-provenance-test@example.invalid'
    & git -C $testRepository add -A
    if ($LASTEXITCODE -ne 0) { throw 'Could not stage temporary Git repository.' }
    & git -C $testRepository commit --quiet -m 'Create build provenance fixture repository'
    if ($LASTEXITCODE -ne 0) { throw 'Could not commit temporary Git repository.' }

    $baselineHash = Get-SaytApplicationSourceTreeHash -RepositoryRoot $testRepository
    $normalizedTestRepository = ConvertTo-SaytComparableAbsolutePath -Path $testRepository
    $extendedTestRepository = '\\?\' + $testRepository
    Assert-Equal (ConvertTo-SaytComparableAbsolutePath -Path $extendedTestRepository) $normalizedTestRepository 'Extended-length Windows paths must normalize to the same repository path.'
    Assert-Equal (Get-SaytApplicationSourceTreeHash -RepositoryRoot $extendedTestRepository) $baselineHash 'Extended-length repository roots must preserve the application source-tree hash.'
    $extendedCleanProvenance = Get-SaytApplicationProvenance -RepositoryRoot $extendedTestRepository
    Assert-Equal $extendedCleanProvenance.workingTreeDirty $false 'Extended-length repository roots must preserve clean working-tree detection.'
    Assert-Equal @($extendedCleanProvenance.dirtyBuildInputPaths).Count 0 'Extended-length repository roots must not invent dirty build inputs.'
    $extendedMemberManifest = '\\?\' + (Join-Path $testRepository 'apps\desktop\src-tauri\Cargo.toml')
    Assert-Equal (Get-SaytRepositoryRelativePath -RepositoryRoot $testRepository -Path $extendedMemberManifest) 'apps\desktop\src-tauri\Cargo.toml' 'Extended-length workspace members inside the repository must remain attributable.'
    Write-TestFile $temporaryRoot 'outside-repository/Cargo.toml' '[package]'
    $outsideWorkspaceMemberRejected = $false
    try {
        Get-SaytRepositoryRelativePath -RepositoryRoot $testRepository -Path (Join-Path $temporaryRoot 'outside-repository\Cargo.toml') | Out-Null
    }
    catch [System.IO.InvalidDataException] {
        $outsideWorkspaceMemberRejected = $true
    }
    Assert-Equal $outsideWorkspaceMemberRejected $true 'A workspace member outside the repository must be rejected after path normalization.'
    $frontendDist = Join-Path $testRepository 'apps\desktop\dist'
    Write-TestFile $testRepository 'apps/desktop/dist/index.html' '<main>first</main>'
    Write-TestFile $testRepository 'apps/desktop/dist/assets/app.js' 'export const app = 1;'
    $frontendArtifactHash = Get-SaytDirectoryTreeHash -DirectoryPath $frontendDist
    Write-TestFile $testRepository 'apps/desktop/dist/index.html' '<main>second</main>'
    $changedFrontendArtifactHash = Get-SaytDirectoryTreeHash -DirectoryPath $frontendDist
    if ($changedFrontendArtifactHash -eq $frontendArtifactHash) {
        throw 'Frontend artifact-tree hash did not change when a built frontend file changed.'
    }
    Assert-Equal (Get-SaytApplicationSourceTreeHash -RepositoryRoot $testRepository) $baselineHash 'Generated frontend output must not alter the application source-tree hash.'
    $sensitivityPaths = @(
        'crates/sayt-dsp/src/lib.rs',
        'crates/sayt-decode/src/lib.rs',
        'crates/sayt-contract/src/lib.rs',
        'apps/desktop/src/App.tsx',
        'apps/desktop/vite.config.ts',
        'apps/desktop/src-tauri/tauri.conf.json',
        'apps/desktop/src-tauri/tauri.alpha.conf.json',
        'apps/desktop/src-tauri/build.rs',
        'Cargo.lock',
        'pnpm-lock.yaml'
    )
    foreach ($relativePath in $sensitivityPaths) {
        $original = [System.IO.File]::ReadAllText((Join-Path $testRepository $relativePath))
        Write-TestFile $testRepository $relativePath ($original + "`nchanged")
        $changedHash = Get-SaytApplicationSourceTreeHash -RepositoryRoot $testRepository
        if ($changedHash -eq $baselineHash) {
            throw "Application source-tree hash did not change when build input '$relativePath' changed."
        }
        Write-TestFile $testRepository $relativePath $original
    }

    $hashBeforeGeneratedChanges = Get-SaytApplicationSourceTreeHash -RepositoryRoot $testRepository
    Write-TestFile $testRepository 'apps/desktop/node_modules/ignored.js' 'updated generated dependency tree'
    Write-TestFile $testRepository 'target/ignored.rs' 'updated build output'
    $hashAfterGeneratedChanges = Get-SaytApplicationSourceTreeHash -RepositoryRoot $testRepository
    Assert-Equal $hashAfterGeneratedChanges $hashBeforeGeneratedChanges 'Generated output must not affect the application source-tree hash.'

    $cleanProvenance = Get-SaytApplicationProvenance -RepositoryRoot $testRepository
    Assert-Equal $cleanProvenance.workingTreeDirty $false 'New Git repository should start clean.'
    Assert-Equal @($cleanProvenance.dirtyBuildInputPaths).Count 0 'Clean repository should have no dirty build inputs.'

    Write-TestFile $testRepository 'crates/sayt-dsp/src/lib.rs' 'pub fn build_input() -> u8 { 200 }'
    $dirtyProvenance = Get-SaytApplicationProvenance -RepositoryRoot $extendedTestRepository
    Assert-Equal $dirtyProvenance.workingTreeDirty $true 'Tracked application source edit must mark the working tree dirty.'
    $diagnosticRepositoryRoot = (Resolve-Path -LiteralPath $testRepository).Path.TrimEnd('\')
    $diagnosticBuildRoots = @(Get-SaytBuildRootRelativePaths -RepositoryRoot $testRepository | ForEach-Object {
        (Get-SaytRepositoryRelativePath -RepositoryRoot $diagnosticRepositoryRoot -Path $_).Replace('\', '/')
    })
    $diagnosticGitDiffPaths = @(& git -C $testRepository -c core.quotePath=false diff --name-only --no-renames HEAD --)
    $diagnosticGitStatus = @(& git -C $testRepository status --porcelain=v1 --untracked-files=all)
    $diagnosticDetails = "Build roots=[$($diagnosticBuildRoots -join ', ')]; Git diff=[$($diagnosticGitDiffPaths -join ', ')]; Git status=[$($diagnosticGitStatus -join ', ')]; reported inputs=[$(@($dirtyProvenance.dirtyBuildInputPaths) -join ', ')]"
    Assert-Contains @($dirtyProvenance.dirtyBuildInputPaths) 'crates/sayt-dsp/src/lib.rs' "Tracked crate change must appear in dirty build inputs. $diagnosticDetails"

    Write-TestFile $testRepository 'apps/desktop/src/new-untracked.tsx' 'export const newInput = true;'
    $untrackedProvenance = Get-SaytApplicationProvenance -RepositoryRoot $extendedTestRepository
    Assert-Contains @($untrackedProvenance.dirtyBuildInputPaths) 'apps/desktop/src/new-untracked.tsx' 'Untracked frontend source must appear in dirty build inputs.'

    Write-TestFile $testRepository 'docs/notes.md' 'updated documentation only'
    $docsOnlyProvenance = Get-SaytApplicationProvenance -RepositoryRoot $extendedTestRepository
    Assert-Equal $docsOnlyProvenance.workingTreeDirty $true 'Documentation-only edit must mark the working tree dirty.'
    if (@($docsOnlyProvenance.dirtyBuildInputPaths) -contains 'docs/notes.md') {
        throw 'Documentation-only edit must not be reported as an application build input.'
    }

    Write-TestFile $testRepository 'apps/desktop/.env.local' 'VITE_ALPHA_MODE=private'
    $ignoredInputProvenance = Get-SaytApplicationProvenance -RepositoryRoot $extendedTestRepository
    Assert-Equal $ignoredInputProvenance.workingTreeDirty $true 'Ignored frontend environment input must mark build provenance dirty.'
    Assert-Contains @($ignoredInputProvenance.dirtyBuildInputPaths) 'apps/desktop/.env.local' 'Ignored frontend environment input must appear in dirty build inputs.'
    $ignoredInputHash = $ignoredInputProvenance.applicationSourceTreeHash
    Write-TestFile $testRepository 'apps/desktop/.env.local' 'VITE_ALPHA_MODE=changed'
    $changedIgnoredInputHash = Get-SaytApplicationSourceTreeHash -RepositoryRoot $testRepository
    if ($changedIgnoredInputHash -eq $ignoredInputHash) {
        throw 'Application source-tree hash did not change when an ignored frontend build input changed.'
    }

    [System.IO.Directory]::CreateDirectory($sessionParent) | Out-Null
    $collisionId = 'fixed-collision'
    $collisionReservation = Join-Path $sessionParent ".SAYT-M1-Physical-$collisionId.reserve"
    [System.IO.File]::WriteAllText($collisionReservation, 'reserved by another process')
    $factoryValues = @($collisionId, 'unique-after-reservation-collision')
    $reservationIndex = 0
    $reserved = New-SaytPhysicalSessionReservation -ParentDirectory $sessionParent -SessionIdFactory {
        param($attempt)
        $value = $factoryValues[$script:reservationIndex]
        $script:reservationIndex++
        return $value
    }
    Assert-Equal $reserved.SessionId 'unique-after-reservation-collision' 'Reservation filename collision must retry with a new ID.'
    Assert-Equal (Test-Path -LiteralPath $collisionReservation) $true 'A colliding reservation owned by another process must remain untouched.'

    $existingDirectoryId = 'existing-directory'
    $existingDirectory = Join-Path $sessionParent "SAYT-M1-Physical-$existingDirectoryId"
    [System.IO.Directory]::CreateDirectory($existingDirectory) | Out-Null
    $foreignFile = Join-Path $existingDirectory 'keep.txt'
    [System.IO.File]::WriteAllText($foreignFile, 'foreign session data')
    $exclusiveCreationRefused = $false
    try { New-SaytExclusiveDirectory -DirectoryPath $existingDirectory | Out-Null }
    catch [System.IO.IOException] { $exclusiveCreationRefused = $true }
    Assert-Equal $exclusiveCreationRefused $true 'Exclusive directory creation must refuse an occupied path.'
    Assert-Equal (Test-Path -LiteralPath $foreignFile -PathType Leaf) $true 'Exclusive directory collision must preserve foreign files.'

    $packageMutexName = 'Local\org.sayt.desktop.alpha.package-build'
    $packageMutex = [System.Threading.Mutex]::new($false, $packageMutexName)
    $ownsPackageMutex = $packageMutex.WaitOne(0)
    if (-not $ownsPackageMutex) { throw 'Could not reserve the package-build mutex for its collision test.' }
    try {
        $packageScript = Join-Path $testRepositoryRoot 'tools\audio-validation\package_windows_alpha.ps1'
        $packageOutputRoot = Join-Path $temporaryRoot 'package-output'
        $previousErrorActionPreference = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        try {
            $packageAttemptOutput = & powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $packageScript -OutputRoot $packageOutputRoot 2>&1
            $packageAttemptExitCode = $LASTEXITCODE
        }
        finally {
            $ErrorActionPreference = $previousErrorActionPreference
        }
        Assert-Equal ($packageAttemptExitCode -ne 0) $true 'A second package process must not enter shared build outputs while the mutex is owned.'
        $packageAttemptText = $packageAttemptOutput | Out-String
        if ($packageAttemptText -notlike '*Another Windows alpha package build is running*') {
            throw "Package-build mutex collision did not return its actionable error. Output: $packageAttemptText"
        }
    }
    finally {
        $packageMutex.ReleaseMutex()
        $packageMutex.Dispose()
    }

    $repositoryNodePin = (Get-Content -LiteralPath (Join-Path $testRepositoryRoot '.node-version') -Raw).Trim()
    $mismatchedNodeVersion = if ($repositoryNodePin -eq '24.16.0') { '24.22.3' } else { '24.16.0' }
    $nodeShimDirectory = Join-Path $temporaryRoot 'node-version-mismatch-shim'
    [System.IO.Directory]::CreateDirectory($nodeShimDirectory) | Out-Null
    Write-TestFile $nodeShimDirectory 'node.cmd' "@echo off`r`necho v$mismatchedNodeVersion`r`nexit /b 0`r`n"
    $nodeMismatchOutputRoot = Join-Path $temporaryRoot 'node-mismatch-package-output'
    $previousPath = $env:Path
    try {
        $env:Path = "$nodeShimDirectory;$previousPath"
        $previousErrorActionPreference = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        try {
            $nodeMismatchOutput = & powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $packageScript -OutputRoot $nodeMismatchOutputRoot 2>&1
            $nodeMismatchExitCode = $LASTEXITCODE
        }
        finally {
            $ErrorActionPreference = $previousErrorActionPreference
        }
    }
    finally {
        $env:Path = $previousPath
    }
    Assert-Equal ($nodeMismatchExitCode -ne 0) $true 'The Windows packager must reject a Node.js version that differs from .node-version.'
    $nodeMismatchText = $nodeMismatchOutput | Out-String
    if ($nodeMismatchText -notlike '*Node.js version mismatch*' -or $nodeMismatchText -notlike "*$mismatchedNodeVersion*") {
        throw "The Node.js pin mismatch did not produce its actionable refusal. Output: $nodeMismatchText"
    }
    Assert-Equal (Test-Path -LiteralPath $nodeMismatchOutputRoot) $false 'A Node.js pin mismatch must fail before creating the package output directory.'

    $directoryFactoryValues = @($existingDirectoryId, 'unique-after-directory-collision')
    $directoryReservationIndex = 0
    $directoryReserved = New-SaytPhysicalSessionReservation -ParentDirectory $sessionParent -SessionIdFactory {
        param($attempt)
        $value = $directoryFactoryValues[$script:directoryReservationIndex]
        $script:directoryReservationIndex++
        return $value
    }
    Assert-Equal $directoryReserved.SessionId 'unique-after-directory-collision' 'Existing session directory must trigger a retry.'
    Assert-Equal (Test-Path -LiteralPath $foreignFile -PathType Leaf) $true 'A colliding session directory must remain untouched.'

    $ownedChild = Join-Path $reserved.SessionRoot 'owned.txt'
    [System.IO.File]::WriteAllText($ownedChild, 'owned')
    $foreignChild = Join-Path $reserved.SessionRoot 'foreign.txt'
    [System.IO.File]::WriteAllText($foreignChild, 'preserve foreign data')
    $cleanupPreservedForeignData = $false
    try {
        Remove-SaytPhysicalSessionDirectory -SessionRoot $reserved.SessionRoot -OwnerMarker $reserved.OwnerMarker -SessionId $reserved.SessionId -ParentDirectory $sessionParent
    }
    catch {
        $cleanupPreservedForeignData = $true
    }
    Assert-Equal $cleanupPreservedForeignData $true 'Cleanup must refuse a nonempty session directory.'
    Assert-Equal (Test-Path -LiteralPath $foreignChild -PathType Leaf) $true 'Cleanup must preserve a foreign file in the session directory.'
    Assert-Equal (Test-Path -LiteralPath $reserved.OwnerMarker -PathType Leaf) $true 'Refused cleanup must preserve its ownership marker.'
    [System.IO.File]::Delete($foreignChild)
    [System.IO.File]::Delete($ownedChild)
    Remove-SaytPhysicalSessionDirectory -SessionRoot $reserved.SessionRoot -OwnerMarker $reserved.OwnerMarker -SessionId $reserved.SessionId -ParentDirectory $sessionParent
    Assert-Equal (Test-Path -LiteralPath $reserved.SessionRoot) $false 'The owner may clean up its partial session directory.'

    $foreignReservation = New-SaytPhysicalSessionReservation -ParentDirectory $sessionParent
    [System.IO.File]::WriteAllText($foreignReservation.OwnerMarker, 'different-owner')
    $cleanupRefused = $false
    try {
        Remove-SaytPhysicalSessionDirectory -SessionRoot $foreignReservation.SessionRoot -OwnerMarker $foreignReservation.OwnerMarker -SessionId $foreignReservation.SessionId -ParentDirectory $sessionParent
    }
    catch {
        $cleanupRefused = $true
    }
    Assert-Equal $cleanupRefused $true 'Cleanup must refuse a mismatched ownership marker.'
    Assert-Equal (Test-Path -LiteralPath $foreignReservation.SessionRoot -PathType Container) $true 'Mismatched ownership directory must remain intact.'

    Write-Output 'PASS: source and artifact hashing, exact Node.js pin enforcement, dirty input attribution, nonzero child-process rejection, exclusive directory and package-build reservation, atomic session collision retry, and owner-scoped cleanup.'
}
catch {
    if ($env:GITHUB_ACTIONS -eq 'true') {
        $failureLine = $_.InvocationInfo.ScriptLineNumber
        $failureMessage = "$($_.Exception.GetType().FullName): $($_.Exception.Message)"
        foreach ($privateRoot in @($testRepositoryRoot, $temporaryRoot, $env:TEMP, $env:USERPROFILE)) {
            if ($privateRoot) {
                $failureMessage = $failureMessage.Replace($privateRoot, '<path>')
            }
        }
        $failureMessage = $failureMessage.Replace('%', '%25').Replace("`r", '%0D').Replace("`n", '%0A').Replace(':', '%3A').Replace(',', '%2C')
        Write-Output "::error file=tools/audio-validation/tests/test_build_provenance.ps1,line=$failureLine,title=Windows build provenance test failure::$failureMessage"
    }
    throw
}
finally {
    if (Test-Path -LiteralPath $temporaryRoot -PathType Container) {
        Remove-Item -LiteralPath $temporaryRoot -Recurse -Force
    }
}
