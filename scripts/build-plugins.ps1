# Builds every plugin and copies the exes listed in payload.txt into payload\. No admin needed.
#   powershell -ExecutionPolicy Bypass -File scripts\build-plugins.ps1
# cargo only rebuilds what changed, so this is also the fast path after editing one plugin.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
# Packaging and local updates expect native target/release paths, not redirected targets.
if ($env:CARGO_TARGET_DIR -or $env:CARGO_BUILD_TARGET_DIR -or $env:CARGO_BUILD_TARGET) {
    throw 'Unset Cargo target directory/target overrides before packaging'
}
function Build([string]$dir, [string[]]$a) {
    Push-Location $dir
    try {
        cargo build --release --locked --message-format=json-render-diagnostics @a | ForEach-Object {
            $message = $_ | ConvertFrom-Json
            if ($message.reason -eq 'compiler-artifact' -and $message.executable) {
                [IO.Path]::GetFullPath($message.executable)
            }
        }
        if ($LASTEXITCODE) { throw "cargo build failed in $dir" }
    } finally { Pop-Location }
}
$isArm64 = $env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq 'Arm64'
$built = @(Build $root '--workspace', '--exclude', 'plugin-launcher' # plugins before the launcher
    Build "$root\plugins\rust-search" @()) # separate workspace (panic = unwind)
$smoothDir = Join-Path $root 'third_party\smooth'
if (-not $isArm64 -and (Test-Path -LiteralPath (Join-Path $smoothDir 'Cargo.toml') -PathType Leaf)) {
    $patch = Join-Path $root 'patches\smooth-ntfs-search.patch'
    git -C $smoothDir apply --check -- $patch
    if ($LASTEXITCODE) { throw "Cannot apply $patch. Check local edits or refresh the patch for the pinned Smooth revision." }
    git -C $smoothDir apply -- $patch
    if ($LASTEXITCODE) { throw "Failed to apply $patch" }
    try {
        $built += @(Build $smoothDir @('-p', 'smooth-shell'))
    } finally {
        git -C $smoothDir apply --reverse -- $patch
        if ($LASTEXITCODE) { throw "Could not reverse $patch. Check third_party/smooth for local changes." }
    }
}
# Validate every expected executable against this build before changing the payload.
$payload = foreach ($l in Get-Content "$root\payload.txt") {
    if ($l -match '^\s*(#|$)') { continue }
    $name, $src = $l -split '=', 2
    $src = $src.Trim()
    $x64Only = $src -match '\s+\[x64\]$'
    if ($x64Only) {
        $src = ($src -replace '\s+\[x64\]$', '').Trim()
        if ($isArm64) { continue }
    }
    $source = [IO.Path]::GetFullPath((Join-Path $root $src))
    if ($built -notcontains $source -or -not (Test-Path -LiteralPath $source -PathType Leaf)) {
        throw "Expected build output not found: $source"
    }
    @{ name = $name.Trim(); source = $source }
}
New-Item -ItemType Directory -Force "$root\payload" | Out-Null
if ($isArm64) {
    Remove-Item -LiteralPath (Join-Path "$root\payload" 'smooth.exe') -Force -ErrorAction SilentlyContinue
}
foreach ($file in $payload) {
    Copy-Item -LiteralPath $file.source -Destination (Join-Path "$root\payload" $file.name) -Force
}
Write-Host "payload\ refreshed"
