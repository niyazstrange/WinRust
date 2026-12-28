# Checks niyazstrange/WinRust-Smooth GitHub Releases/latest, verifies SHA-256 checksums,
# backs up installed files under C:\Program Files\, stops smooth.exe cleanly (--quit),
# swaps in updated WinRust + Smooth executables, keeps [general] updates = false in Smooth's
# config.toml, updates version.txt, and restarts smooth.exe.
#
# Examples:
#   powershell -ExecutionPolicy Bypass -File scripts\laptop-updater.ps1 -DryRun
#   powershell -ExecutionPolicy Bypass -File scripts\laptop-updater.ps1   # Run as Administrator
param(
    [string]$Repo = 'niyazstrange/WinRust-Smooth',
    [string]$ProgramFilesDir = $env:ProgramFiles,
    [string]$VersionFile = '',
    [string]$BackupRoot = (Join-Path $env:ProgramData 'plugin-launcher\backups'),
    [int]$KeepBackups = 3,
    [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

if ([string]::IsNullOrWhiteSpace($ProgramFilesDir)) {
    $ProgramFilesDir = 'C:\Program Files'
}
$winRustHome = Join-Path $ProgramFilesDir 'WinRust'
$topbarDir = Join-Path $ProgramFilesDir 'topbar'
$smoothExe = Join-Path $topbarDir 'smooth.exe'
$installerExe = Join-Path $winRustHome 'WinRust.exe'
if ([string]::IsNullOrWhiteSpace($VersionFile)) {
    $VersionFile = Join-Path $winRustHome 'version.txt'
}

# Windows PowerShell 5.1 defaults to older TLS versions on some systems.
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$headers = @{
    'User-Agent' = 'WinRust-Smooth-LaptopUpdater/2.0'
    'Accept'     = 'application/vnd.github+json'
}

function Test-IsAdmin {
    $id = [Security.Principal.WindowsIdentity]::GetCurrent()
    $p = New-Object Security.Principal.WindowsPrincipal($id)
    return $p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

function Read-ExpectedHash([string]$SumsPath, [string]$AssetName) {
    foreach ($line in Get-Content -LiteralPath $SumsPath) {
        $trimmed = $line.Trim()
        if ($trimmed -match '^([0-9a-fA-F]{64})\s+\*?(.+)$') {
            if ($Matches[2].Trim() -ieq $AssetName) {
                return $Matches[1].ToLowerInvariant()
            }
        }
    }
    throw "SHA-256 entry for '$AssetName' not found in $SumsPath"
}

function Assert-FileHash([string]$FilePath, [string]$ExpectedHash, [string]$Label) {
    $actual = (Get-FileHash -LiteralPath $FilePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $ExpectedHash) {
        throw "SHA-256 mismatch for $Label! Expected $ExpectedHash, got $actual"
    }
    Write-Host "SHA-256 verified ($Label): $actual"
}

function Get-InstalledTargets([string]$Pf) {
    # Matches src/update/release_targets.rs 1:1.
    $map = [ordered]@{
        'winrust-dev-dl.exe' = @(Join-Path $Pf 'WinRust\winrust-dev-dl.exe')
        'smooth.exe'         = @(Join-Path $Pf 'topbar\smooth.exe')
        'topbar.exe'         = @(Join-Path $Pf 'topbar\topbar.exe')
        'reshell.exe'        = @(Join-Path $Pf 'topbar\reshell.exe')
        'oxid-settings.exe'  = @(Join-Path $Pf 'topbar\oxid-settings.exe')
        'rusty-lyrics.exe'   = @(Join-Path $Pf 'topbar\rusty-lyrics.exe')
        'rust-explorer.exe'  = @((Join-Path $Pf 'rust-explorer\rust-explorer.exe'), (Join-Path $Pf 'winrust-files\rs-files.exe'))
        'rs-shell.exe'       = @(Join-Path $Pf 'rust-explorer\rs-shell.exe')
        'Task manager.exe'   = @(Join-Path $Pf 'rtaskmgr\rtaskmgr-win32.exe')
        'rs-du.exe'          = @(Join-Path $Pf 'rtaskmgr\rs-du.exe')
        'debloat.exe'        = @((Join-Path $Pf 'rtaskmgr\debloat.exe'), (Join-Path $Pf 'debloat\debloat.exe'))
        'rs.exe'             = @(Join-Path $Pf 'rs-search\rs.exe')
        'rs-launcher.exe'    = @(Join-Path $Pf 'rs-search\rs-launcher.exe')
        'wiztree.exe'        = @(Join-Path $Pf 'winrust-disk\wiztree.exe')
        'photoview.exe'      = @(Join-Path $Pf 'photoview\photoview.exe')
        'rust-settings.exe'  = @(Join-Path $Pf 'rust-settings\rust-settings.exe')
        'rs-wallpaper.exe'   = @(Join-Path $Pf 'rust-settings\rs-wallpaper.exe')
        'rust-shortcuts.exe' = @(Join-Path $Pf 'rust-shortcuts\rust-shortcuts.exe')
        'wintools.exe'       = @(Join-Path $Pf 'wintools\wintools.exe')
        'purge.exe'          = @(Join-Path $Pf 'purge\purge.exe')
    }
    $targets = @()
    foreach ($assetName in $map.Keys) {
        foreach ($dst in $map[$assetName]) {
            if (Test-Path -LiteralPath $dst -PathType Leaf) {
                $targets += [PSCustomObject]@{ Asset = $assetName; Dest = $dst }
            }
        }
    }
    return $targets
}

function Get-CurrentVersion([string]$VerFile) {
    if (Test-Path -LiteralPath $VerFile -PathType Leaf) {
        $v = (Get-Content -LiteralPath $VerFile -Raw).Trim()
        if ($v) { return $v }
    }
    $arp = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\WinRust'
    if (Test-Path -LiteralPath $arp) {
        $dv = (Get-ItemProperty -LiteralPath $arp -Name DisplayVersion -ErrorAction SilentlyContinue).DisplayVersion
        if ($dv) {
            return $(if ($dv.StartsWith('v')) { $dv } else { "v$dv" })
        }
    }
    return ''
}

function Ensure-SmoothUpdatesDisabled {
    $cfgDir = Join-Path $env:LOCALAPPDATA 'Smooth'
    $cfgPath = Join-Path $cfgDir 'config.toml'
    if (-not (Test-Path -LiteralPath $cfgDir -PathType Container)) {
        New-Item -ItemType Directory -Force -Path $cfgDir | Out-Null
    }
    $lines = if (Test-Path -LiteralPath $cfgPath -PathType Leaf) {
        @(Get-Content -LiteralPath $cfgPath)
    } else {
        @()
    }
    $out = New-Object System.Collections.Generic.List[string]
    $inGeneral = $false
    $sawGeneral = $false
    $wroteUpdates = $false
    foreach ($line in $lines) {
        $t = $line.Trim()
        if ($t.StartsWith('[') -and $t.EndsWith(']')) {
            if ($inGeneral -and -not $wroteUpdates) {
                $out.Add('updates = false')
                $wroteUpdates = $true
            }
            $inGeneral = ($t -eq '[general]')
            if ($inGeneral) { $sawGeneral = $true }
            $out.Add($line)
            continue
        }
        if ($inGeneral -and $t -match '^updates(\s|=|$)') {
            if (-not $wroteUpdates) {
                $out.Add('updates = false')
                $wroteUpdates = $true
            }
            continue
        }
        $out.Add($line)
    }
    if ($inGeneral -and -not $wroteUpdates) {
        $out.Add('updates = false')
    }
    if (-not $sawGeneral) {
        $head = @('[general]', 'updates = false')
        if ($out.Count -gt 0) { $head += '' }
        $out.InsertRange(0, [string[]]$head)
    }
    [IO.File]::WriteAllText($cfgPath, (($out -join "`n") + "`n"), [Text.Encoding]::UTF8)
}

function Stop-SmoothClean([string]$Exe) {
    $running = @(Get-Process -Name 'smooth' -ErrorAction SilentlyContinue)
    if ($running.Count -eq 0) { return $false }
    Write-Host 'Stopping smooth.exe cleanly (--quit)...'
    if (Test-Path -LiteralPath $Exe -PathType Leaf) {
        & $Exe --quit | Out-Null
    } elseif ($running[0].Path -and (Test-Path -LiteralPath $running[0].Path -PathType Leaf)) {
        & $running[0].Path --quit | Out-Null
    }
    for ($i = 0; $i -lt 50; $i++) {
        if (@(Get-Process -Name 'smooth' -ErrorAction SilentlyContinue).Count -eq 0) { return $true }
        Start-Sleep -Milliseconds 200
    }
    Write-Warning 'smooth.exe did not exit within 10 s; forcing stop...'
    Get-Process -Name 'smooth' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500
    return $true
}

function Start-SmoothSafe([string]$Exe) {
    if (-not (Test-Path -LiteralPath $Exe -PathType Leaf)) {
        Write-Warning "smooth.exe not found at $Exe; skipping restart."
        return
    }
    # Prefer the registered unelevated logon task so Smooth does not inherit admin elevation.
    cmd /c "schtasks /Run /TN smooth >nul 2>&1"
    if ($LASTEXITCODE -eq 0) {
        Write-Host 'Restarted Smooth via scheduled task.'
        return
    }
    Write-Host "Starting $Exe..."
    Start-Process -FilePath $Exe -WorkingDirectory (Split-Path -Parent $Exe) | Out-Null
}

function Replace-ExeSafe([string]$Src, [string]$Dst) {
    $old = "$Dst.old"
    Remove-Item -LiteralPath $old -Force -ErrorAction SilentlyContinue
    for ($attempt = 1; $attempt -le 10; $attempt++) {
        try {
            Copy-Item -LiteralPath $Src -Destination $Dst -Force
            return
        } catch {
            if (Test-Path -LiteralPath $Dst -PathType Leaf) {
                try {
                    Rename-Item -LiteralPath $Dst -NewName (Split-Path -Leaf $old) -Force -ErrorAction Stop
                    Copy-Item -LiteralPath $Src -Destination $Dst -Force
                    return
                } catch { }
            }
            if ($attempt -eq 10) { throw }
            Start-Sleep -Milliseconds 300
        }
    }
}

$apiUrl = "https://api.github.com/repos/$Repo/releases/latest"
$release = Invoke-RestMethod -Uri $apiUrl -Headers $headers -TimeoutSec 30
$latestTag = [string]$release.tag_name
if ([string]::IsNullOrWhiteSpace($latestTag)) {
    throw "GitHub Releases API did not return a tag_name for $Repo"
}

$currentTag = Get-CurrentVersion -VerFile $VersionFile
if ($currentTag -eq $latestTag) {
    # Already up to date: exit quietly.
    exit 0
}

$zipAsset = $release.assets | Where-Object { $_.name -eq 'WinRust-exes.zip' } | Select-Object -First 1
$sumAsset = $release.assets | Where-Object { $_.name -eq 'SHA256SUMS.txt' } | Select-Object -First 1
$exeAsset = $release.assets | Where-Object { $_.name -eq 'WinRust.exe' } | Select-Object -First 1
if (-not $zipAsset -or -not $sumAsset) {
    throw "Release $latestTag is missing WinRust-exes.zip or SHA256SUMS.txt"
}

$targets = @(Get-InstalledTargets -Pf $ProgramFilesDir)
$updateInstaller = (Test-Path -LiteralPath $installerExe -PathType Leaf) -and ($null -ne $exeAsset)

if ($DryRun) {
    Write-Host "[DryRun] Repo:         $Repo"
    Write-Host "[DryRun] IsAdmin:      $(Test-IsAdmin)"
    Write-Host "[DryRun] Current tag:  $(if ($currentTag) { $currentTag } else { '(none)' })"
    Write-Host "[DryRun] Latest tag:   $latestTag"
    Write-Host "[DryRun] VersionFile:  $VersionFile"
    Write-Host "[DryRun] BackupRoot:   $BackupRoot"
    Write-Host "[DryRun] Update WinRust.exe: $updateInstaller ($installerExe)"
    Write-Host "[DryRun] smooth.exe running: $(@(Get-Process -Name 'smooth' -ErrorAction SilentlyContinue).Count -gt 0)"
    Write-Host "[DryRun] Installed targets to update ($($targets.Count)):"
    foreach ($t in $targets) {
        Write-Host "  - $($t.Asset) -> $($t.Dest)"
    }
    exit 0
}

if (-not (Test-IsAdmin)) {
    throw "Administrator privileges are required to update files under $ProgramFilesDir. Re-run in an elevated PowerShell window."
}

if ($targets.Count -eq 0 -and -not $updateInstaller) {
    Write-Host "No installed WinRust/Smooth components found under $ProgramFilesDir."
    exit 0
}

$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$tempRoot = Join-Path ([IO.Path]::GetTempPath()) ("winrust-update-$stamp-" + [guid]::NewGuid().ToString('N'))
$zipPath = Join-Path $tempRoot 'WinRust-exes.zip'
$sumPath = Join-Path $tempRoot 'SHA256SUMS.txt'
$dlInstaller = Join-Path $tempRoot 'WinRust.exe'
$stageDir = Join-Path $tempRoot 'stage'
$backupDir = Join-Path $BackupRoot "backup-$stamp"
$backedUp = @()
$wasStopped = $false
$swapStarted = $false

try {
    New-Item -ItemType Directory -Force -Path $tempRoot, $stageDir | Out-Null

    Write-Host "Downloading release assets for $latestTag from $Repo..."
    Invoke-WebRequest -Uri $sumAsset.browser_download_url -Headers $headers -OutFile $sumPath -TimeoutSec 60
    Invoke-WebRequest -Uri $zipAsset.browser_download_url -Headers $headers -OutFile $zipPath -TimeoutSec 300
    Assert-FileHash -FilePath $zipPath -ExpectedHash (Read-ExpectedHash -SumsPath $sumPath -AssetName 'WinRust-exes.zip') -Label 'WinRust-exes.zip'

    if ($updateInstaller) {
        Invoke-WebRequest -Uri $exeAsset.browser_download_url -Headers $headers -OutFile $dlInstaller -TimeoutSec 300
        Assert-FileHash -FilePath $dlInstaller -ExpectedHash (Read-ExpectedHash -SumsPath $sumPath -AssetName 'WinRust.exe') -Label 'WinRust.exe'
    }

    Expand-Archive -LiteralPath $zipPath -DestinationPath $stageDir -Force

    # Build backup directory preserving each target's relative path under Program Files.
    New-Item -ItemType Directory -Force -Path $backupDir | Out-Null
    $toBackup = @()
    foreach ($t in $targets) { $toBackup += $t.Dest }
    if ($updateInstaller) { $toBackup += $installerExe }

    foreach ($file in $toBackup) {
        $rel = $file.Substring($ProgramFilesDir.Length).TrimStart('\', '/')
        $bakPath = Join-Path $backupDir $rel
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $bakPath) | Out-Null
        Copy-Item -LiteralPath $file -Destination $bakPath -Force
        $backedUp += [PSCustomObject]@{ Orig = $file; Bak = $bakPath }
    }
    Write-Host "Backed up $($backedUp.Count) file(s) -> $backupDir"

    $wasStopped = Stop-SmoothClean -Exe $smoothExe
    $swapStarted = $true

    if ($updateInstaller) {
        Write-Host "Updating $installerExe..."
        Replace-ExeSafe -Src $dlInstaller -Dst $installerExe
    }

    foreach ($t in $targets) {
        $src = Join-Path $stageDir $t.Asset
        if (-not (Test-Path -LiteralPath $src -PathType Leaf)) {
            Write-Warning "Skipping $($t.Asset): not found in WinRust-exes.zip"
            continue
        }
        Write-Host "Updating $($t.Dest)..."
        Replace-ExeSafe -Src $src -Dst $t.Dest
    }

    if (Test-Path -LiteralPath $smoothExe -PathType Leaf) {
        Ensure-SmoothUpdatesDisabled
    }

    $verParent = Split-Path -Parent $VersionFile
    if ($verParent -and -not (Test-Path -LiteralPath $verParent -PathType Container)) {
        New-Item -ItemType Directory -Force -Path $verParent | Out-Null
    }
    [IO.File]::WriteAllText($VersionFile, "$latestTag`n", [Text.Encoding]::UTF8)

    if ($KeepBackups -gt 0 -and (Test-Path -LiteralPath $BackupRoot -PathType Container)) {
        Get-ChildItem -LiteralPath $BackupRoot -Directory -Filter 'backup-*' |
            Sort-Object Name -Descending |
            Select-Object -Skip $KeepBackups |
            Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    }

    if ($wasStopped -or (Test-Path -LiteralPath $smoothExe -PathType Leaf)) {
        Start-SmoothSafe -Exe $smoothExe
    }
    Write-Host "Updated $Repo to $latestTag successfully."
} catch {
    if ($swapStarted -and $backedUp.Count -gt 0) {
        Write-Warning "Update failed; rolling back from $backupDir..."
        foreach ($entry in $backedUp) {
            try {
                Replace-ExeSafe -Src $entry.Bak -Dst $entry.Orig
            } catch {
                Write-Warning "Rollback failed for $($entry.Orig): $($_.Exception.Message)"
            }
        }
    }
    if ($wasStopped) {
        try {
            Start-SmoothSafe -Exe $smoothExe
        } catch {
            Write-Warning "Failed to restart smooth.exe after rollback: $($_.Exception.Message)"
        }
    }
    throw
} finally {
    if (Test-Path -LiteralPath $tempRoot -PathType Container) {
        Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction SilentlyContinue
    }
}
