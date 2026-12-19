[CmdletBinding()]
param(
    [switch]$PrepareOnly,
    [string]$ApplicationPath,
    [string]$SessionRootParent
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repositoryRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
. (Join-Path $PSScriptRoot 'build_provenance.ps1')

$sessionReservation = $null
$sessionSucceeded = $false
$preserveFailureSession = $false
$logsPath = $null

try {
    if (-not $SessionRootParent) {
        $SessionRootParent = $env:TEMP
    }
    if (-not $SessionRootParent) {
        throw 'A temporary directory is unavailable. Set TEMP or pass -SessionRootParent.'
    }

    $sessionReservation = New-SaytPhysicalSessionReservation -ParentDirectory $SessionRootParent
    $sessionRoot = $sessionReservation.SessionRoot
    $fixturePath = Join-Path $sessionRoot 'fixtures'
    $logsPath = Join-Path $sessionRoot 'logs'
    [System.IO.Directory]::CreateDirectory($fixturePath) | Out-Null
    [System.IO.Directory]::CreateDirectory($logsPath) | Out-Null

    if (-not $ApplicationPath) {
        $releaseRoot = Join-Path $env:LOCALAPPDATA 'SAYT\releases'
        $latestPackage = if (Test-Path -LiteralPath $releaseRoot -PathType Container) {
            Get-ChildItem -LiteralPath $releaseRoot -Directory -Filter 'SAYT-Windows-Alpha-*' |
                Where-Object {
                    (Test-Path -LiteralPath (Join-Path $_.FullName 'SAYT.exe') -PathType Leaf) -and
                    (Test-Path -LiteralPath (Join-Path $_.FullName 'BUILD-INFO.json') -PathType Leaf)
                } |
                Sort-Object -Property LastWriteTimeUtc -Descending |
                Select-Object -First 1
        }
        if ($latestPackage) {
            $ApplicationPath = Join-Path $latestPackage.FullName 'SAYT.exe'
        }
        else {
            $ApplicationPath = Join-Path $repositoryRoot 'target\release\sayt-desktop.exe'
        }
    }
    $ApplicationPath = [System.IO.Path]::GetFullPath($ApplicationPath)
    $buildInfoPath = Join-Path (Split-Path -Parent $ApplicationPath) 'BUILD-INFO.json'
    $fixtureGenerator = Join-Path $repositoryRoot 'tools\audio-validation\generate_fixtures.py'
    $fixtureVerifier = Join-Path $repositoryRoot 'tools\audio-validation\verify_fixtures.py'
    $pythonLauncher = Get-Command py -ErrorAction Stop

    $generatorOutput = & $pythonLauncher.Source -3 $fixtureGenerator --output-dir $fixturePath 2>&1
    $generatorExitCode = $LASTEXITCODE
    $generatorOutput | Out-File -LiteralPath (Join-Path $logsPath 'fixture-generation.txt') -Encoding utf8
    if ($generatorExitCode -ne 0) {
        throw "Fixture generation failed with exit code $generatorExitCode. See fixture-generation.txt."
    }

    $verifierOutput = & $pythonLauncher.Source -3 $fixtureVerifier --input-dir $fixturePath 2>&1
    $verifierExitCode = $LASTEXITCODE
    $verifierOutput | Out-File -LiteralPath (Join-Path $logsPath 'fixture-verification.txt') -Encoding utf8
    if ($verifierExitCode -ne 0) {
        throw "Fixture verification failed with exit code $verifierExitCode. See fixture-verification.txt."
    }
    $verificationResult = ($verifierOutput | ForEach-Object { $_.ToString() } | Where-Object { $_ -like 'Result: *' } | Select-Object -Last 1)
    if ($verificationResult -ne 'Result: ALL CHECKS PASSED') {
        throw 'Fixture verifier did not report ALL CHECKS PASSED. No audio test was started.'
    }

    $applicationExists = Test-Path -LiteralPath $ApplicationPath -PathType Leaf
    if (-not $PrepareOnly -and -not $applicationExists) {
        throw "The standalone Tauri application is missing: $ApplicationPath"
    }

    $provenance = Get-SaytApplicationProvenance -RepositoryRoot $repositoryRoot
    $buildInfo = $null
    if (Test-Path -LiteralPath $buildInfoPath -PathType Leaf) {
        $buildInfo = Get-Content -LiteralPath $buildInfoPath -Raw | ConvertFrom-Json
        if ($buildInfo.tauriIdentifier -ne 'org.sayt.desktop.alpha') {
            throw 'The executable build metadata does not identify the isolated private alpha app profile.'
        }
        if ($applicationExists) {
            $applicationSha256 = Get-SaytSha256 -Path $ApplicationPath
            if ($buildInfo.executableSha256 -ne $applicationSha256) {
                throw 'The executable hash does not match its adjacent BUILD-INFO.json; refusing to launch an unverified binary.'
            }
            if ($buildInfo.applicationSourceTreeHash -ne $provenance.applicationSourceTreeHash) {
                throw 'The executable build source hash does not match the current application source tree.'
            }
            $frontendDist = Join-Path $repositoryRoot 'target\windows-alpha\frontend-dist'
            $currentFrontendArtifactHash = Get-SaytDirectoryTreeHash -DirectoryPath $frontendDist
            if ($buildInfo.frontendArtifactTreeHash -ne $currentFrontendArtifactHash) {
                throw 'The executable frontend artifact hash does not match the current production frontend build.'
            }
        }
    }
    elseif (-not $PrepareOnly) {
        throw "Build provenance is missing beside the executable: $buildInfoPath"
    }

    $operatingSystem = Get-CimInstance Win32_OperatingSystem
    $manifestPath = Join-Path $fixturePath 'manifest.json'
    $fixtureManifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    $metadata = [ordered]@{
        preparedAtUtc = [DateTime]::UtcNow.ToString('o')
        sessionId = $sessionReservation.SessionId
        repositoryRoot = $repositoryRoot
        gitHeadSha = $provenance.gitHeadSha
        applicationSourceTreeHash = $provenance.applicationSourceTreeHash
        workingTreeDirty = $provenance.workingTreeDirty
        dirtyBuildInputPaths = @($provenance.dirtyBuildInputPaths)
        applicationPath = $ApplicationPath
        applicationSha256 = if ($applicationExists) { Get-SaytSha256 -Path $ApplicationPath } else { $null }
        buildInfoPath = if (Test-Path -LiteralPath $buildInfoPath -PathType Leaf) { $buildInfoPath } else { $null }
        buildInfo = $buildInfo
        operatingSystem = $operatingSystem.Caption
        operatingSystemVersion = $operatingSystem.Version
        operatingSystemBuild = $operatingSystem.BuildNumber
        pythonVersion = (& $pythonLauncher.Source -3 --version 2>&1 | Out-String).Trim()
        fixtureGeneratorVersion = $fixtureManifest.generator_version
        fixtureDirectory = $fixturePath
        fixtureManifestPath = $manifestPath
        fixtureManifestSha256 = Get-SaytSha256 -Path $manifestPath
        fixtureVerification = $verificationResult -replace '^Result: ', ''
        stdoutLog = Join-Path $logsPath 'application-stdout.txt'
        stderrLog = Join-Path $logsPath 'application-stderr.log'
        processId = $null
        processExitCode = $null
        finishedAtUtc = $null
    }

    $metadataPath = Join-Path $sessionRoot 'session.json'
    $metadata | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $metadataPath -Encoding utf8
    if ($PrepareOnly) {
        $sessionSucceeded = $true
        Write-Output "Prepared physical acceptance session: $sessionRoot"
        Write-Output "Metadata: $metadataPath"
        Write-Output "Fixture manifest SHA-256: $($metadata.fixtureManifestSha256)"
        Write-Output "Application SHA-256: $($metadata.applicationSha256)"
        Write-Output "Application source tree hash: $($metadata.applicationSourceTreeHash)"
        exit 0
    }

    $process = Start-Process -FilePath $ApplicationPath -PassThru -Wait -NoNewWindow `
        -RedirectStandardOutput $metadata.stdoutLog -RedirectStandardError $metadata.stderrLog
    $metadata.processId = $process.Id
    $metadata.processExitCode = $process.ExitCode
    $metadata.finishedAtUtc = [DateTime]::UtcNow.ToString('o')
    $metadata | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $metadataPath -Encoding utf8
    Assert-SaytProcessExitCode -ProcessName 'SAYT' -ExitCode $metadata.processExitCode
    $sessionSucceeded = $true
    Write-Output "Physical acceptance session completed: $sessionRoot"
    Write-Output "Process exit code: $($metadata.processExitCode)"
    Write-Output "Application stdout: $($metadata.stdoutLog)"
    Write-Output "Application stderr: $($metadata.stderrLog)"
}
catch {
    if ($logsPath -and (Test-Path -LiteralPath $logsPath -PathType Container)) {
        $errorLogPath = Join-Path $logsPath 'launcher-error.txt'
        try {
            $_ | Out-String | Set-Content -LiteralPath $errorLogPath -Encoding utf8
            $preserveFailureSession = Test-Path -LiteralPath $errorLogPath -PathType Leaf
        }
        catch {
            $preserveFailureSession = $false
        }
    }
    if ($preserveFailureSession -and $sessionReservation) {
        Write-Warning "Launcher failure diagnostics preserved at: $($sessionReservation.SessionRoot)"
    }
    throw
}
finally {
    if ($sessionReservation -and -not $sessionSucceeded -and -not $preserveFailureSession) {
        Remove-SaytPhysicalSessionDirectory `
            -SessionRoot $sessionReservation.SessionRoot `
            -OwnerMarker $sessionReservation.OwnerMarker `
            -SessionId $sessionReservation.SessionId `
            -ParentDirectory $SessionRootParent
    }
}
