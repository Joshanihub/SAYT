[CmdletBinding()]
param(
    [switch]$PrepareOnly
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$logsPath = $null

try {
    $repositoryRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
    $applicationPath = Join-Path $repositoryRoot 'target\release\sayt-desktop.exe'
    $fixtureGenerator = Join-Path $repositoryRoot 'tools\audio-validation\generate_fixtures.py'
    $fixtureVerifier = Join-Path $repositoryRoot 'tools\audio-validation\verify_fixtures.py'
    $pythonLauncher = Get-Command py -ErrorAction Stop
    $sessionId = '{0}-{1}' -f (Get-Date -Format 'yyyyMMdd-HHmmss'), [guid]::NewGuid().ToString('N')
    $sessionRoot = Join-Path $env:TEMP "SAYT-M1-Physical-$sessionId"
    $fixturePath = Join-Path $sessionRoot 'fixtures'
    $logsPath = Join-Path $sessionRoot 'logs'

    if (Test-Path -LiteralPath $sessionRoot) {
        throw "Refusing to reuse an existing physical-session directory: $sessionRoot"
    }

    New-Item -ItemType Directory -Path $fixturePath -Force | Out-Null
    New-Item -ItemType Directory -Path $logsPath -Force | Out-Null

    $generatorOutput = & $pythonLauncher.Source -3 $fixtureGenerator --output-dir $fixturePath 2>&1
    $generatorOutput | Out-File -LiteralPath (Join-Path $logsPath 'fixture-generation.txt') -Encoding utf8
    if ($LASTEXITCODE -ne 0) {
        throw "Fixture generation failed with exit code $LASTEXITCODE. See fixture-generation.txt."
    }

    $verifierOutput = & $pythonLauncher.Source -3 $fixtureVerifier --input-dir $fixturePath 2>&1
    $verifierOutput | Out-File -LiteralPath (Join-Path $logsPath 'fixture-verification.txt') -Encoding utf8
    if ($LASTEXITCODE -ne 0) {
        throw "Fixture verification failed with exit code $LASTEXITCODE. See fixture-verification.txt."
    }
    $verificationResult = ($verifierOutput | ForEach-Object { $_.ToString() } | Where-Object { $_ -like 'Result: *' } | Select-Object -Last 1)
    if ($verificationResult -ne 'Result: ALL CHECKS PASSED') {
        throw 'Fixture verifier did not report ALL CHECKS PASSED. No audio test was started.'
    }

    if (-not $PrepareOnly -and -not (Test-Path -LiteralPath $applicationPath -PathType Leaf)) {
        throw "The standalone Tauri application is missing: $applicationPath"
    }

    $operatingSystem = Get-CimInstance Win32_OperatingSystem
    $applicationSourceCommit = (& git -C $repositoryRoot log -1 --format=%H -- apps/desktop/src apps/desktop/src-tauri crates/sayt-engine crates/sayt-library).Trim()
    $manifestPath = Join-Path $fixturePath 'manifest.json'
    $fixtureManifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    $metadata = [ordered]@{
        preparedAtLocal = (Get-Date).ToString('o')
        repositoryHead = (& git -C $repositoryRoot rev-parse HEAD).Trim()
        applicationSourceCommit = $applicationSourceCommit
        applicationPath = $applicationPath
        applicationSha256 = if (Test-Path -LiteralPath $applicationPath -PathType Leaf) { (Get-FileHash -LiteralPath $applicationPath -Algorithm SHA256).Hash } else { $null }
        operatingSystem = $operatingSystem.Caption
        operatingSystemVersion = $operatingSystem.Version
        operatingSystemBuild = $operatingSystem.BuildNumber
        pythonVersion = (& $pythonLauncher.Source -3 --version 2>&1 | Out-String).Trim()
        fixtureGeneratorVersion = $fixtureManifest.generator_version
        fixtureDirectory = $fixturePath
        fixtureManifestSha256 = (Get-FileHash -LiteralPath $manifestPath -Algorithm SHA256).Hash
        fixtureVerification = $verificationResult -replace '^Result: ', ''
        stdoutLog = Join-Path $logsPath 'application-stdout.txt'
        stderrLog = Join-Path $logsPath 'application-stderr.log'
        processExitCode = $null
        finishedAtLocal = $null
    }

    if ($PrepareOnly) {
        $metadata | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $sessionRoot 'session.json') -Encoding utf8
        Write-Output ($metadata | ConvertTo-Json -Depth 4)
        return
    }

    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.MessageBox]::Show(
        "Verified fixtures are ready. In the native file picker, open:`r`n$fixturePath`r`n`r`nSAYT will open after you close this message.",
        'SAYT M1 physical test',
        [System.Windows.Forms.MessageBoxButtons]::OK,
        [System.Windows.Forms.MessageBoxIcon]::Information
    ) | Out-Null

    $process = Start-Process -FilePath $applicationPath -WorkingDirectory (Split-Path $applicationPath) -RedirectStandardOutput $metadata.stdoutLog -RedirectStandardError $metadata.stderrLog -PassThru -Wait
    $metadata.processExitCode = $process.ExitCode
    $metadata.finishedAtLocal = (Get-Date).ToString('o')
    $metadata | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $sessionRoot 'session.json') -Encoding utf8

    [System.Windows.Forms.MessageBox]::Show(
        "SAYT closed. Your test logs were saved locally. No files or commands are needed from you; return the physical observations in FOUNDER_PHYSICAL_TEST_SESSION.md.",
        'SAYT M1 physical test complete',
        [System.Windows.Forms.MessageBoxButtons]::OK,
        [System.Windows.Forms.MessageBoxIcon]::Information
    ) | Out-Null
}
catch {
    $failureMessage = $_.Exception.Message
    if ($logsPath -and (Test-Path -LiteralPath $logsPath)) {
        $failureMessage | Set-Content -LiteralPath (Join-Path $logsPath 'launcher-error.txt') -Encoding utf8
    }
    if (-not $PrepareOnly) {
        Add-Type -AssemblyName System.Windows.Forms
        [System.Windows.Forms.MessageBox]::Show(
            "The physical-test preflight stopped safely:`r`n$failureMessage`r`n`r`nNo audio test was started.",
            'SAYT physical-test preflight failed',
            [System.Windows.Forms.MessageBoxButtons]::OK,
            [System.Windows.Forms.MessageBoxIcon]::Error
        ) | Out-Null
    }
    throw
}
