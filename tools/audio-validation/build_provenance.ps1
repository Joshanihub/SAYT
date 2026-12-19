Set-StrictMode -Version Latest

if (-not ('SaytDirectoryCreationNative' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class SaytDirectoryCreationNative
{
    [DllImport("kernel32.dll", EntryPoint = "CreateDirectoryW", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern bool CreateDirectory(string path, IntPtr securityAttributes);
}
'@
}

function New-SaytExclusiveDirectory {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$DirectoryPath
    )

    $resolvedPath = [System.IO.Path]::GetFullPath($DirectoryPath)
    if ([SaytDirectoryCreationNative]::CreateDirectory($resolvedPath, [IntPtr]::Zero)) {
        return $resolvedPath
    }

    $win32Error = [System.Runtime.InteropServices.Marshal]::GetLastWin32Error()
    if ($win32Error -eq 183 -or $win32Error -eq 80) {
        throw [System.IO.IOException]::new("Directory path is already occupied; preserving the existing path: $resolvedPath")
    }
    throw [System.ComponentModel.Win32Exception]::new($win32Error, "Could not exclusively create directory: $resolvedPath")
}

function Get-SaytSha256 {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$Path
    )

    $stream = [System.IO.File]::OpenRead($Path)
    $sha256 = [System.Security.Cryptography.SHA256]::Create()
    try {
        return ([System.BitConverter]::ToString($sha256.ComputeHash($stream))).Replace('-', '').ToLowerInvariant()
    }
    finally {
        $sha256.Dispose()
        $stream.Dispose()
    }
}

function Assert-SaytProcessExitCode {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$ProcessName,
        [Parameter(Mandatory = $true)]
        [int]$ExitCode
    )

    if ($ExitCode -ne 0) {
        throw [System.InvalidOperationException]::new("$ProcessName exited with code $ExitCode.")
    }
}

function ConvertTo-SaytComparableAbsolutePath {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$Path
    )

    $extendedUncPrefix = '\\?\UNC\'
    $extendedPathPrefix = '\\?\'
    $normalizedPath = $Path
    if ($normalizedPath.StartsWith($extendedUncPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        $normalizedPath = '\\' + $normalizedPath.Substring($extendedUncPrefix.Length)
    }
    elseif ($normalizedPath.StartsWith($extendedPathPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        $normalizedPath = $normalizedPath.Substring($extendedPathPrefix.Length)
    }

    $normalizedPath = [System.IO.Path]::GetFullPath($normalizedPath)
    if ($normalizedPath.StartsWith($extendedUncPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        $normalizedPath = '\\' + $normalizedPath.Substring($extendedUncPrefix.Length)
    }
    elseif ($normalizedPath.StartsWith($extendedPathPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        $normalizedPath = $normalizedPath.Substring($extendedPathPrefix.Length)
    }
    return $normalizedPath.TrimEnd('\')
}

function Get-SaytRepositoryRelativePath {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$RepositoryRoot,
        [Parameter(Mandatory = $true)]
        [string]$Path
    )

    $normalizedRoot = ConvertTo-SaytComparableAbsolutePath -Path $RepositoryRoot
    $normalizedPath = ConvertTo-SaytComparableAbsolutePath -Path $Path
    $rootPrefix = $normalizedRoot + '\'
    if (-not $normalizedPath.StartsWith($rootPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw [System.IO.InvalidDataException]::new("Workspace member is outside repository: $Path")
    }
    return $normalizedPath.Substring($rootPrefix.Length)
}

function Get-SaytBuildRootRelativePaths {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$RepositoryRoot
    )

    $resolvedRoot = ConvertTo-SaytComparableAbsolutePath -Path (Resolve-Path -LiteralPath $RepositoryRoot).ProviderPath
    $manifestPath = Join-Path $resolvedRoot 'Cargo.toml'
    if (-not (Test-Path -LiteralPath $manifestPath -PathType Leaf)) {
        throw "Cargo workspace manifest not found: $manifestPath"
    }

    $metadataOutput = & cargo metadata --no-deps --format-version 1 --manifest-path $manifestPath
    if ($LASTEXITCODE -ne 0) {
        throw "cargo metadata failed with exit code $LASTEXITCODE while discovering build inputs."
    }
    $workspaceMetadata = ($metadataOutput -join "`n") | ConvertFrom-Json
    $workspaceMemberIds = @($workspaceMetadata.workspace_members)
    $workspacePackages = @($workspaceMetadata.packages | Where-Object { $workspaceMemberIds -contains $_.id })
    if ($workspacePackages.Count -eq 0) {
        throw 'cargo metadata returned no workspace packages; refusing to record incomplete build provenance.'
    }

    $rootPaths = New-Object 'System.Collections.Generic.List[string]'
    foreach ($workspacePackage in $workspacePackages) {
        $relativeManifestPath = Get-SaytRepositoryRelativePath -RepositoryRoot $resolvedRoot -Path $workspacePackage.manifest_path
        $relativePackageRoot = Split-Path -Parent $relativeManifestPath
        $packageRoot = [System.IO.Path]::GetFullPath((Join-Path $resolvedRoot $relativePackageRoot))
        $rootPaths.Add($packageRoot)
    }

    $desktopRoot = Join-Path $resolvedRoot 'apps\desktop'
    if (-not (Test-Path -LiteralPath $desktopRoot -PathType Container)) {
        throw "Desktop application source directory not found: $desktopRoot"
    }
    $rootPaths.Add([System.IO.Path]::GetFullPath($desktopRoot))

    $fixedInputs = @(
        'Cargo.toml',
        'Cargo.lock',
        'rust-toolchain.toml',
        'rustfmt.toml',
        'clippy.toml',
        '.node-version',
        'package.json',
        'pnpm-lock.yaml',
        'pnpm-workspace.yaml',
        '.npmrc'
    )
    foreach ($relativePath in $fixedInputs) {
        $candidate = Join-Path $resolvedRoot $relativePath
        if (Test-Path -LiteralPath $candidate -PathType Leaf) {
            $rootPaths.Add([System.IO.Path]::GetFullPath($candidate))
        }
    }

    $cargoConfigRoot = Join-Path $resolvedRoot '.cargo'
    if (Test-Path -LiteralPath $cargoConfigRoot -PathType Container) {
        $rootPaths.Add([System.IO.Path]::GetFullPath($cargoConfigRoot))
    }

    return @($rootPaths | Sort-Object -Unique)
}

function Get-SaytBuildInputFiles {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$RepositoryRoot
    )

    $resolvedRoot = ConvertTo-SaytComparableAbsolutePath -Path (Resolve-Path -LiteralPath $RepositoryRoot).ProviderPath
    $excludedDirectoryNames = @('.git', 'target', 'node_modules', 'dist', 'coverage', '.turbo', '.next', '.vite', 'gen')
    $files = New-Object 'System.Collections.Generic.List[string]'
    foreach ($inputRoot in (Get-SaytBuildRootRelativePaths -RepositoryRoot $resolvedRoot)) {
        if (Test-Path -LiteralPath $inputRoot -PathType Leaf) {
            $files.Add([System.IO.Path]::GetFullPath($inputRoot))
            continue
        }

        $pendingDirectories = New-Object 'System.Collections.Generic.Stack[string]'
        $pendingDirectories.Push($inputRoot)
        while ($pendingDirectories.Count -gt 0) {
            $currentDirectory = $pendingDirectories.Pop()
            foreach ($entry in [System.IO.Directory]::GetFileSystemEntries($currentDirectory)) {
                $attributes = [System.IO.File]::GetAttributes($entry)
                if (($attributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0) {
                    continue
                }
                if (($attributes -band [System.IO.FileAttributes]::Directory) -ne 0) {
                    $directoryName = [System.IO.Path]::GetFileName($entry)
                    if ($excludedDirectoryNames -notcontains $directoryName) {
                        $pendingDirectories.Push($entry)
                    }
                }
                else {
                    $files.Add([System.IO.Path]::GetFullPath($entry))
                }
            }
        }
    }

    return @($files | Sort-Object -Unique)
}

function Get-SaytApplicationSourceTreeHash {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$RepositoryRoot
    )

    $resolvedRoot = ConvertTo-SaytComparableAbsolutePath -Path (Resolve-Path -LiteralPath $RepositoryRoot).ProviderPath
    $files = @(Get-SaytBuildInputFiles -RepositoryRoot $resolvedRoot)
    if ($files.Count -eq 0) {
        throw 'No build input files were discovered; refusing to produce an application source hash.'
    }

    $canonicalEntries = New-Object 'System.Collections.Generic.List[string]'
    foreach ($filePath in $files) {
        $relativePath = (Get-SaytRepositoryRelativePath -RepositoryRoot $resolvedRoot -Path $filePath).Replace('\', '/')
        $fileHash = Get-SaytSha256 -Path $filePath
        $fileLength = (Get-Item -LiteralPath $filePath).Length
        $canonicalEntries.Add("$relativePath`0$fileLength`0$fileHash`n")
    }

    $canonicalEntries.Sort([System.StringComparer]::Ordinal)
    $canonicalBytes = [System.Text.Encoding]::UTF8.GetBytes(($canonicalEntries -join ''))
    $sha256 = [System.Security.Cryptography.SHA256]::Create()
    try {
        return ([System.BitConverter]::ToString($sha256.ComputeHash($canonicalBytes))).Replace('-', '').ToLowerInvariant()
    }
    finally {
        $sha256.Dispose()
    }
}

function Get-SaytDirectoryTreeHash {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$DirectoryPath
    )

    $requestedDirectory = [System.IO.Path]::GetFullPath($DirectoryPath)
    if (-not (Test-Path -LiteralPath $requestedDirectory -PathType Container)) {
        throw "Artifact directory does not exist: $DirectoryPath"
    }
    $rootAttributes = [System.IO.File]::GetAttributes($requestedDirectory)
    if (($rootAttributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0) {
        throw "Artifact directory must not be a junction or symbolic link: $requestedDirectory"
    }
    $resolvedDirectory = (Resolve-Path -LiteralPath $requestedDirectory).Path
    if (-not $resolvedDirectory.Equals($requestedDirectory, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "Artifact directory resolution changed its path: $requestedDirectory"
    }

    $canonicalEntries = New-Object 'System.Collections.Generic.List[string]'
    $pendingDirectories = New-Object 'System.Collections.Generic.Stack[string]'
    $pendingDirectories.Push($resolvedDirectory)
    while ($pendingDirectories.Count -gt 0) {
        $currentDirectory = $pendingDirectories.Pop()
        foreach ($entry in [System.IO.Directory]::GetFileSystemEntries($currentDirectory)) {
            $attributes = [System.IO.File]::GetAttributes($entry)
            if (($attributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0) {
                throw "Artifact tree contains a junction or symbolic link: $entry"
            }
            if (($attributes -band [System.IO.FileAttributes]::Directory) -ne 0) {
                $pendingDirectories.Push($entry)
                continue
            }

            $relativePath = $entry.Substring($resolvedDirectory.Length).TrimStart('\').Replace('\', '/')
            $fileLength = (Get-Item -LiteralPath $entry).Length
            $fileHash = Get-SaytSha256 -Path $entry
            $canonicalEntries.Add("$relativePath`0$fileLength`0$fileHash`n")
        }
    }

    $canonicalEntries.Sort([System.StringComparer]::Ordinal)
    $canonicalBytes = [System.Text.Encoding]::UTF8.GetBytes(($canonicalEntries -join ''))
    $sha256 = [System.Security.Cryptography.SHA256]::Create()
    try {
        return ([System.BitConverter]::ToString($sha256.ComputeHash($canonicalBytes))).Replace('-', '').ToLowerInvariant()
    }
    finally { $sha256.Dispose() }
}

function Test-SaytBuildInputRelativePath {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$RelativePath,
        [Parameter(Mandatory = $true)]
        [string[]]$BuildRootRelativePaths
    )

    $normalizedPath = $RelativePath.Replace('\', '/')
    while ($normalizedPath.StartsWith('./', [System.StringComparison]::Ordinal) -or
        $normalizedPath.StartsWith('.\', [System.StringComparison]::Ordinal)) {
        $normalizedPath = $normalizedPath.Substring(2)
    }
    $excludedDirectoryNames = @('.git', 'target', 'node_modules', 'dist', 'coverage', '.turbo', '.next', '.vite', 'gen')
    foreach ($pathSegment in $normalizedPath.Split('/')) {
        if ($excludedDirectoryNames -contains $pathSegment) {
            return $false
        }
    }
    $fileInputNames = @('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'rustfmt.toml', 'clippy.toml', '.node-version', 'package.json', 'pnpm-lock.yaml', 'pnpm-workspace.yaml', '.npmrc')
    foreach ($buildRoot in $BuildRootRelativePaths) {
        $normalizedRoot = $buildRoot.Replace('\', '/').TrimEnd('/')
        if ($fileInputNames -contains $normalizedRoot) {
            if ($normalizedPath.Equals($normalizedRoot, [System.StringComparison]::OrdinalIgnoreCase)) {
                return $true
            }
            continue
        }
        if ($normalizedPath.Equals($normalizedRoot, [System.StringComparison]::OrdinalIgnoreCase) -or
            $normalizedPath.StartsWith($normalizedRoot + '/', [System.StringComparison]::OrdinalIgnoreCase)) {
            return $true
        }
    }

    return $false
}

function Get-SaytApplicationProvenance {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$RepositoryRoot
    )

    $resolvedRoot = ConvertTo-SaytComparableAbsolutePath -Path (Resolve-Path -LiteralPath $RepositoryRoot).ProviderPath
    $buildRoots = @(Get-SaytBuildRootRelativePaths -RepositoryRoot $resolvedRoot | ForEach-Object {
        Get-SaytRepositoryRelativePath -RepositoryRoot $resolvedRoot -Path $_
    })
    $gitHeadSha = (& git -C $resolvedRoot rev-parse HEAD).Trim()
    if ($LASTEXITCODE -ne 0 -or $gitHeadSha -notmatch '^[0-9a-fA-F]{40,64}$') {
        throw 'Unable to resolve the current Git HEAD for application build provenance.'
    }

    $workingTreeStatus = @(& git -C $resolvedRoot status --porcelain=v1 --untracked-files=all)
    if ($LASTEXITCODE -ne 0) {
        throw 'Unable to read Git working-tree status for application build provenance.'
    }

    $changedTrackedPaths = @(& git -C $resolvedRoot -c core.quotePath=false diff --name-only --no-renames HEAD --)
    if ($LASTEXITCODE -ne 0) {
        throw 'Unable to inspect changed tracked files for application build provenance.'
    }
    $untrackedPaths = @(& git -C $resolvedRoot -c core.quotePath=false ls-files --others --exclude-standard)
    if ($LASTEXITCODE -ne 0) {
        throw 'Unable to inspect untracked files for application build provenance.'
    }
    $ignoredFrontendPaths = @(& git -C $resolvedRoot -c core.quotePath=false ls-files --others --ignored --exclude-standard -- apps/desktop)
    if ($LASTEXITCODE -ne 0) {
        throw 'Unable to inspect ignored frontend files for application build provenance.'
    }

    $dirtyBuildInputPaths = @(
        @($changedTrackedPaths + $untrackedPaths + $ignoredFrontendPaths) |
            Where-Object { $_ -and (Test-SaytBuildInputRelativePath -RelativePath $_ -BuildRootRelativePaths $buildRoots) } |
            ForEach-Object { $_.Replace('\', '/') } |
            Sort-Object -Unique
    )

    return [pscustomobject][ordered]@{
        gitHeadSha = $gitHeadSha.ToLowerInvariant()
        applicationSourceTreeHash = Get-SaytApplicationSourceTreeHash -RepositoryRoot $resolvedRoot
        workingTreeDirty = ($workingTreeStatus.Count -gt 0 -or $dirtyBuildInputPaths.Count -gt 0)
        dirtyBuildInputPaths = $dirtyBuildInputPaths
    }
}

function New-SaytPhysicalSessionReservation {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$ParentDirectory,
        [scriptblock]$SessionIdFactory,
        [ValidateRange(1, 100)]
        [int]$MaximumAttempts = 32
    )

    $resolvedParent = [System.IO.Path]::GetFullPath($ParentDirectory)
    [System.IO.Directory]::CreateDirectory($resolvedParent) | Out-Null
    for ($attempt = 1; $attempt -le $MaximumAttempts; $attempt++) {
        if ($SessionIdFactory) {
            $sessionId = [string](& $SessionIdFactory $attempt)
        }
        else {
            $sessionId = '{0}-{1}' -f [DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss-fffffffZ'), [guid]::NewGuid().ToString('N')
        }
        if ($sessionId -notmatch '^[A-Za-z0-9-]{1,100}$') {
            throw 'Session ID factory returned an unsafe or empty session ID.'
        }
        $sessionRoot = Join-Path $resolvedParent "SAYT-M1-Physical-$sessionId"
        $reservationPath = Join-Path $resolvedParent ".SAYT-M1-Physical-$sessionId.reserve"
        $reservationStream = $null
        $ownsReservation = $false
        $sessionOwnerMarker = Join-Path $sessionRoot '.sayt-session-owner'
        $ownsOwnerMarker = $false

        try {
            $reservationStream = [System.IO.File]::Open(
                $reservationPath,
                [System.IO.FileMode]::CreateNew,
                [System.IO.FileAccess]::Write,
                [System.IO.FileShare]::None
            )
            $ownsReservation = $true
            $reservationBytes = [System.Text.Encoding]::UTF8.GetBytes($sessionId)
            $reservationStream.Write($reservationBytes, 0, $reservationBytes.Length)
            $reservationStream.Flush()

            if ([System.IO.Directory]::Exists($sessionRoot) -or [System.IO.File]::Exists($sessionRoot)) {
                $reservationStream.Dispose()
                $reservationStream = $null
                [System.IO.File]::Delete($reservationPath)
                $ownsReservation = $false
                continue
            }

            New-SaytExclusiveDirectory -DirectoryPath $sessionRoot | Out-Null
            $markerStream = [System.IO.File]::Open(
                $sessionOwnerMarker,
                [System.IO.FileMode]::CreateNew,
                [System.IO.FileAccess]::Write,
                [System.IO.FileShare]::None
            )
            $ownsOwnerMarker = $true
            try {
                $markerBytes = [System.Text.Encoding]::UTF8.GetBytes($sessionId)
                $markerStream.Write($markerBytes, 0, $markerBytes.Length)
                $markerStream.Flush()
            }
            finally {
                $markerStream.Dispose()
            }
            $reservationStream.Dispose()
            $reservationStream = $null
            [System.IO.File]::Delete($reservationPath)
            $ownsReservation = $false

            return [pscustomobject]@{
                SessionId = $sessionId
                SessionRoot = $sessionRoot
                OwnerMarker = $sessionOwnerMarker
            }
        }
        catch [System.IO.IOException] {
            if ($reservationStream) {
                $reservationStream.Dispose()
                $reservationStream = $null
            }
            if ($ownsReservation -and [System.IO.File]::Exists($reservationPath)) {
                [System.IO.File]::Delete($reservationPath)
                $ownsReservation = $false
            }
            Remove-SaytReservationRootAfterFailure -SessionRoot $sessionRoot -OwnerMarker $sessionOwnerMarker -SessionId $sessionId -ParentDirectory $resolvedParent -OwnsOwnerMarker $ownsOwnerMarker
            if ($attempt -eq $MaximumAttempts) {
                throw "Could not reserve a unique audio validation session after $MaximumAttempts collisions."
            }
        }
        catch {
            if ($reservationStream) {
                $reservationStream.Dispose()
                $reservationStream = $null
            }
            if ($ownsReservation -and [System.IO.File]::Exists($reservationPath)) {
                [System.IO.File]::Delete($reservationPath)
                $ownsReservation = $false
            }
            Remove-SaytReservationRootAfterFailure -SessionRoot $sessionRoot -OwnerMarker $sessionOwnerMarker -SessionId $sessionId -ParentDirectory $resolvedParent -OwnsOwnerMarker $ownsOwnerMarker
            throw
        }
    }

    throw "Could not reserve a unique audio validation session after $MaximumAttempts collisions."
}

function Remove-SaytReservationRootAfterFailure {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)][string]$SessionRoot,
        [Parameter(Mandatory = $true)][string]$OwnerMarker,
        [Parameter(Mandatory = $true)][string]$SessionId,
        [Parameter(Mandatory = $true)][string]$ParentDirectory,
        [Parameter(Mandatory = $true)][bool]$OwnsOwnerMarker
    )

    $resolvedParent = [System.IO.Path]::GetFullPath($ParentDirectory).TrimEnd('\')
    $resolvedRoot = [System.IO.Path]::GetFullPath($SessionRoot)
    $resolvedMarker = [System.IO.Path]::GetFullPath($OwnerMarker)
    if (-not $OwnsOwnerMarker -or
        -not $resolvedRoot.StartsWith($resolvedParent + '\', [System.StringComparison]::OrdinalIgnoreCase) -or
        -not $resolvedMarker.Equals((Join-Path $resolvedRoot '.sayt-session-owner'), [System.StringComparison]::OrdinalIgnoreCase) -or
        -not [System.IO.File]::Exists($resolvedMarker) -or
        [System.IO.File]::ReadAllText($resolvedMarker) -ne $SessionId) {
        return
    }

    $rootEntries = @([System.IO.Directory]::GetFileSystemEntries($resolvedRoot))
    if ($rootEntries.Count -ne 1 -or
        -not $rootEntries[0].Equals($resolvedMarker, [System.StringComparison]::OrdinalIgnoreCase)) {
        return
    }

    [System.IO.File]::Delete($resolvedMarker)
    try {
        # Non-recursive deletion preserves any files created by another process.
        [System.IO.Directory]::Delete($resolvedRoot, $false)
    }
    catch [System.IO.IOException] {
        # A new entry appeared after reservation; keep the directory and its contents.
    }
}

function Remove-SaytPhysicalSessionDirectory {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$SessionRoot,
        [Parameter(Mandatory = $true)]
        [string]$OwnerMarker,
        [Parameter(Mandatory = $true)]
        [string]$SessionId,
        [Parameter(Mandatory = $true)]
        [string]$ParentDirectory
    )

    $resolvedParent = [System.IO.Path]::GetFullPath($ParentDirectory).TrimEnd('\')
    $resolvedSessionRoot = [System.IO.Path]::GetFullPath($SessionRoot)
    $resolvedOwnerMarker = [System.IO.Path]::GetFullPath($OwnerMarker)
    if (-not $resolvedSessionRoot.StartsWith($resolvedParent + '\', [System.StringComparison]::OrdinalIgnoreCase) -or
        -not $resolvedOwnerMarker.Equals((Join-Path $resolvedSessionRoot '.sayt-session-owner'), [System.StringComparison]::OrdinalIgnoreCase) -or
        -not [System.IO.File]::Exists($resolvedOwnerMarker)) {
        throw 'Refusing to clean up a session directory without its validated ownership marker.'
    }

    if ([System.IO.File]::ReadAllText($resolvedOwnerMarker) -ne $SessionId) {
        throw 'Refusing to clean up a session directory whose ownership marker does not match.'
    }
    $otherEntries = @([System.IO.Directory]::GetFileSystemEntries($resolvedSessionRoot) | Where-Object {
        -not $_.Equals($resolvedOwnerMarker, [System.StringComparison]::OrdinalIgnoreCase)
    })
    if ($otherEntries.Count -gt 0) {
        throw 'The session directory contains files outside this cleanup operation and was preserved.'
    }
    [System.IO.File]::Delete($resolvedOwnerMarker)
    try {
        [System.IO.Directory]::Delete($resolvedSessionRoot, $false)
    }
    catch [System.IO.IOException] {
        throw 'The session directory changed during cleanup and was preserved.'
    }
}
