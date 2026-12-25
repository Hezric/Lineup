#requires -Version 7.0
$Tool = $args[0]
$ToolArguments = @(if ($args.Count -gt 1) { $args[1..($args.Count - 1)] })
if (!$Tool) { throw 'Specify the build tool and its arguments.' }
$ErrorActionPreference = 'Stop'
$repo = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$identity = if ($IsWindows) { $repo.ToLowerInvariant() } else { $repo }
$hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($identity))).Substring(0, 16).ToLowerInvariant()
$name = [IO.Path]::GetFileName($repo).ToLowerInvariant() -replace '[^a-z0-9-]', '-'
$toolPath = if ([IO.Path]::IsPathRooted($Tool) -and [IO.File]::Exists($Tool)) {
    $Tool
} else {
    (Get-Command $Tool -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
}
$candidates = if ($IsWindows) {
    [Environment]::GetEnvironmentVariable('TEMP', 'Machine')
    [Environment]::GetEnvironmentVariable('TEMP', 'User')
} else { $(if ($env:TMPDIR) { $env:TMPDIR } else { '/tmp' }) }
$lock = $null
foreach ($candidate in $candidates) {
    if (!$candidate) { continue }
    try {
        $temp = [IO.Path]::GetFullPath($candidate)
        if (![IO.Directory]::Exists($temp)) { throw 'Directory does not exist.' }
        $cache = Join-Path $temp "$name-cargo-$hash"
        if ([IO.Path]::GetDirectoryName($cache) -ne $temp.TrimEnd([IO.Path]::DirectorySeparatorChar)) { throw 'Cache escaped system temp.' }
        $lock = [IO.File]::Open("$cache.lock", 'OpenOrCreate', 'ReadWrite', 'None')
        break
    } catch {
        $reason = $_.Exception
        while ($reason.InnerException) { $reason = $reason.InnerException }
        if (($reason.HResult -band 0xffff) -in 32, 33) { throw 'The project build cache is busy.' }
        Write-Warning "Cannot use temp candidate $candidate : $($reason.Message)"
    }
}
if (!$lock) { throw 'No writable system temp is available, or the project cache is busy.' }
$previous = $env:CARGO_BUILD_BUILD_DIR
$location = Get-Location
$comparison = if ($IsWindows) { [StringComparer]::OrdinalIgnoreCase } else { [StringComparer]::Ordinal }
$reparse = [IO.FileAttributes]::ReparsePoint
try {
    if ([IO.Directory]::Exists($cache)) {
        if ([IO.File]::GetAttributes($cache) -band $reparse) { throw 'Cache is a reparse point.' }
        $marker = Join-Path $cache '.project-root'
        if (![IO.File]::Exists($marker) -or ([IO.File]::GetAttributes($marker) -band $reparse) -or [IO.File]::ReadAllText($marker) -ne $identity) { throw 'Cache ownership does not match this checkout.' }
        $files = [Collections.Generic.List[IO.FileInfo]]::new()
        $directories = [Collections.Generic.List[IO.DirectoryInfo]]::new()
        $pending = [Collections.Generic.Stack[IO.DirectoryInfo]]::new()
        $pending.Push([IO.DirectoryInfo]::new($cache))
        [long]$bytes = 0
        while ($pending.Count) {
            foreach ($entry in $pending.Pop().EnumerateFileSystemInfos()) {
                if ($entry.Attributes -band $reparse) { throw "Cache contains a reparse point: $($entry.FullName)" }
                if ($entry -is [IO.DirectoryInfo]) { $directories.Add($entry); $pending.Push($entry) } else { $files.Add($entry); $bytes += $entry.Length }
            }
        }
        if ($bytes -gt 8GB -or [IO.Directory]::GetLastWriteTimeUtc($cache) -lt [DateTime]::UtcNow.AddDays(-7)) {
            foreach ($file in $files) {
                $held = [IO.File]::Open($file.FullName, 'Open', 'Read', 'None')
                $held.Dispose()
            }
            $expected = [Collections.Generic.HashSet[string]]::new($comparison)
            foreach ($file in $files) { $null = $expected.Add($file.FullName) }
            foreach ($directory in $directories) { $null = $expected.Add($directory.FullName) }
            foreach ($directory in (@([IO.DirectoryInfo]::new($cache)) + $directories.ToArray())) {
                $directory.Refresh()
                if (!$directory.Exists -or ($directory.Attributes -band $reparse)) { throw 'Cache directory changed during pruning.' }
                foreach ($entry in $directory.EnumerateFileSystemInfos()) {
                    if (($entry.Attributes -band $reparse) -or !$expected.Remove($entry.FullName)) { throw 'Cache contains unexpected entries.' }
                }
            }
            if ($expected.Count) { throw 'Cache entries changed during pruning.' }
            foreach ($file in $files) {
                if ($comparison.Equals($file.FullName, $marker)) { continue }
                $file.Refresh()
                if (!$file.Exists -or ($file.Attributes -band $reparse)) { throw 'Cache file changed during pruning.' }
                $file.IsReadOnly = $false
                $file.Delete()
            }
            $directories.Reverse()
            foreach ($directory in $directories) {
                $directory.Refresh()
                if (!$directory.Exists -or ($directory.Attributes -band $reparse)) { throw 'Cache directory changed during pruning.' }
                $directory.Delete()
            }
            $remaining = @([IO.DirectoryInfo]::new($cache).EnumerateFileSystemInfos())
            if ($remaining.Count -ne 1 -or !$comparison.Equals($remaining[0].Name, '.project-root') -or ($remaining[0].Attributes -band $reparse)) { throw 'Cache contains unexpected entries.' }
            Write-Host "Pruned project build cache ($bytes bytes)."
        }
    }
    [IO.Directory]::CreateDirectory($cache) | Out-Null
    [IO.File]::WriteAllText((Join-Path $cache '.project-root'), $identity, [Text.UTF8Encoding]::new($false))
    $env:CARGO_BUILD_BUILD_DIR = $cache
    Write-Host "Project build cache: $cache (prune before use: 8 GiB / 7 days)."
    Set-Location -LiteralPath $repo
    & $toolPath @ToolArguments
    $result = $LASTEXITCODE
    [IO.Directory]::SetLastWriteTimeUtc($cache, [DateTime]::UtcNow)
} finally {
    Set-Location -LiteralPath $location
    $env:CARGO_BUILD_BUILD_DIR = $previous
    $lock.Dispose()
}
exit $result
