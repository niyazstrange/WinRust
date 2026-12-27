# Checks niyazstrange/WinRust GitHub Releases/latest, verifies WinRust-exes.zip SHA-256,
# backs up the current install folder, stops smooth.exe cleanly, swaps in the new files,
# and restarts smooth.exe.
#
# Examples:
#   powershell -ExecutionPolicy Bypass -File scripts\laptop-updater.ps1 -DryRun
#   powershell -ExecutionPolicy Bypass -File scripts\laptop-updater.ps1 -InstallDir "$env:LOCALAPPDATA\WinRust\apps"
param(
    [string]$Repo = 'niyazstrange/WinRust',
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'WinRust\apps'),
    [string]$VersionFile = '',
    [string]$BackupRoot = (Join-Path $env:LOCALAPPDATA 'WinRust\backups'),
    [int]$KeepBackups = 3,
    [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

if ([string]::IsNullOrWhiteSpace($VersionFile)) {
    $VersionFile = Join-Path $InstallDir 'version.txt'
}

# Windows PowerShell 5.1 defaults to older TLS versions on some systems.
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$headers = @{
    'User-Agent' = 'WinRust-Smooth-LaptopUpdater/1.0'
    'Accept'     = 'application/vnd.github+json'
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

function Stop-SmoothClean([string]$SmoothExe) {
    $running = @(Get-Process -Name 'smooth' -ErrorAction SilentlyContinue)
    if ($running.Count -eq 0) {
        return $false
    }
    Write-Host "Stopping smooth.exe cleanly (--quit)..."
    if (Test-Path -LiteralPath $SmoothExe -PathType Leaf) {
        & $SmoothExe --quit | Out-Null
    } else {
        $firstPath = $running[0].Path
        if ($firstPath -and (Test-Path -LiteralPath $firstPath -PathType Leaf)) {
            & $firstPath --quit | Out-Null
        }
    }
    for ($i = 0; $i -lt 50; $i++) {
        if (@(Get-Process -Name 'smooth' -ErrorAction SilentlyContinue).Count -eq 0) {
            return $true
        }
        Start-Sleep -Milliseconds 200
    }
    Write-Warning "smooth.exe did not exit within 10 s; forcing stop..."
    Get-Process -Name 'smooth' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500
    return $true
}

function Start-SmoothSafe([string]$SmoothExe) {
    if (Test-Path -LiteralPath $SmoothExe -PathType Leaf) {
        Write-Host "Starting $SmoothExe..."
        Start-Process -FilePath $SmoothExe -WorkingDirectory (Split-Path -Parent $SmoothExe) | Out-Null
    } else {
        Write-Warning "smooth.exe not found at $SmoothExe; skipping restart."
    }
}

$apiUrl = "https://api.github.com/repos/$Repo/releases/latest"
$release = Invoke-RestMethod -Uri $apiUrl -Headers $headers -TimeoutSec 30
$latestTag = [string]$release.tag_name
if ([string]::IsNullOrWhiteSpace($latestTag)) {
    throw "GitHub Releases API did not return a tag_name for $Repo"
}

$currentTag = ''
if (Test-Path -LiteralPath $VersionFile -PathType Leaf) {
    $currentTag = (Get-Content -LiteralPath $VersionFile -Raw).Trim()
}

if ($currentTag -eq $latestTag) {
    # Already up to date: exit quietly.
    exit 0
}

$zipAsset = $release.assets | Where-Object { $_.name -eq 'WinRust-exes.zip' } | Select-Object -First 1
$sumAsset = $release.assets | Where-Object { $_.name -eq 'SHA256SUMS.txt' } | Select-Object -First 1
if (-not $zipAsset -or -not $sumAsset) {
    throw "Release $latestTag is missing WinRust-exes.zip or SHA256SUMS.txt"
}

if ($DryRun) {
    Write-Host "[DryRun] Repo:        $Repo"
    Write-Host "[DryRun] Current tag: $(if ($currentTag) { $currentTag } else { '(none)' })"
    Write-Host "[DryRun] Latest tag:  $latestTag"
    Write-Host "[DryRun] InstallDir:  $InstallDir"
    Write-Host "[DryRun] VersionFile: $VersionFile"
    Write-Host "[DryRun] BackupRoot:  $BackupRoot"
    Write-Host "[DryRun] Would download: $($zipAsset.browser_download_url)"
    Write-Host "[DryRun] Would verify:   $($sumAsset.browser_download_url)"
    Write-Host "[DryRun] smooth.exe running: $(@(Get-Process -Name 'smooth' -ErrorAction SilentlyContinue).Count -gt 0)"
    exit 0
}

$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$tempRoot = Join-Path ([IO.Path]::GetTempPath()) ("winrust-update-$stamp-" + [guid]::NewGuid().ToString('N'))
$zipPath = Join-Path $tempRoot 'WinRust-exes.zip'
$sumPath = Join-Path $tempRoot 'SHA256SUMS.txt'
$stageDir = Join-Path $tempRoot 'stage'
$backupDir = Join-Path $BackupRoot "backup-$stamp"
$smoothExe = Join-Path $InstallDir 'smooth.exe'
$didBackup = $false
$wasStopped = $false
$swapStarted = $false

try {
    New-Item -ItemType Directory -Force -Path $tempRoot, $stageDir | Out-Null

    Write-Host "Downloading WinRust-exes.zip and SHA256SUMS.txt for $latestTag..."
    Invoke-WebRequest -Uri $sumAsset.browser_download_url -Headers $headers -OutFile $sumPath -TimeoutSec 60
    Invoke-WebRequest -Uri $zipAsset.browser_download_url -Headers $headers -OutFile $zipPath -TimeoutSec 300

    $expectedHash = Read-ExpectedHash -SumsPath $sumPath -AssetName 'WinRust-exes.zip'
    $actualHash = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualHash -ne $expectedHash) {
        throw "SHA-256 mismatch for WinRust-exes.zip! Expected $expectedHash, got $actualHash"
    }
    Write-Host "SHA-256 verified: $actualHash"

    Expand-Archive -LiteralPath $zipPath -DestinationPath $stageDir -Force
    $stagedFiles = @(Get-ChildItem -LiteralPath $stageDir -File)
    if ($stagedFiles.Count -eq 0) {
        throw 'Extracted WinRust-exes.zip contained no files.'
    }

    if (Test-Path -LiteralPath $InstallDir -PathType Container) {
        if (@(Get-ChildItem -LiteralPath $InstallDir -Force).Count -gt 0) {
            Write-Host "Backing up $InstallDir -> $backupDir"
            New-Item -ItemType Directory -Force -Path $backupDir | Out-Null
            Copy-Item -Path (Join-Path $InstallDir '*') -Destination $backupDir -Recurse -Force
            $didBackup = $true
        }
    } else {
        New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    }

    $wasStopped = Stop-SmoothClean -SmoothExe $smoothExe
    $swapStarted = $true

    Write-Host "Installing $($stagedFiles.Count) file(s) into $InstallDir..."
    foreach ($f in $stagedFiles) {
        $dst = Join-Path $InstallDir $f.Name
        $copied = $false
        for ($attempt = 1; $attempt -le 10; $attempt++) {
            try {
                Copy-Item -LiteralPath $f.FullName -Destination $dst -Force
                $copied = $true
                break
            } catch {
                if ($attempt -eq 10) { throw }
                Start-Sleep -Milliseconds 300
            }
        }
        if (-not $copied) { throw "Failed to copy $($f.Name) to $dst" }
    }

    $versionParent = Split-Path -Parent $VersionFile
    if ($versionParent -and -not (Test-Path -LiteralPath $versionParent -PathType Container)) {
        New-Item -ItemType Directory -Force -Path $versionParent | Out-Null
    }
    [IO.File]::WriteAllText($VersionFile, "$latestTag`n", [Text.Encoding]::UTF8)

    if ($didBackup -and $KeepBackups -gt 0 -and (Test-Path -LiteralPath $BackupRoot -PathType Container)) {
        Get-ChildItem -LiteralPath $BackupRoot -Directory -Filter 'backup-*' |
            Sort-Object Name -Descending |
            Select-Object -Skip $KeepBackups |
            Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    }

    Start-SmoothSafe -SmoothExe $smoothExe
    Write-Host "Updated $Repo to $latestTag successfully."
} catch {
    if ($swapStarted -and $didBackup -and (Test-Path -LiteralPath $backupDir -PathType Container)) {
        Write-Warning "Update failed; rolling back from $backupDir..."
        try {
            Copy-Item -Path (Join-Path $backupDir '*') -Destination $InstallDir -Recurse -Force
        } catch {
            Write-Warning "Rollback copy error: $($_.Exception.Message)"
        }
    }
    if ($wasStopped) {
        try {
            if (Test-Path -LiteralPath $smoothExe -PathType Leaf) {
                Start-SmoothSafe -SmoothExe $smoothExe
            }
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
