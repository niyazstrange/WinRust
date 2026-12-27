# Collision & Priority Rules

This repository (`niyazstrange/WinRust`) is a personal **GPL-3.0** mashup fork combining **WinRust** (`HuhDept/WinRust`) with **Smooth** (`fursonek/smooth`, pinned as a git submodule at `third_party/smooth`). When features overlap between upstream repos, apply these rules:

1. **Taskbar / Shell UI — `fursonek/smooth` wins on x64**
   - `smooth.exe` is built from `third_party/smooth` and installed as the default bar on Windows x64.
   - WinRust's `topbar.exe` remains a dormant optional fallback (selectable via the taskbar gear panel in the installer) and the active fallback on ARM64 (where Smooth is skipped).
   - `reshell.exe` is not started in Smooth mode so its watchdog does not conflict with Smooth's own detached `--guard`/`--watch` process.

2. **File Search — WinRust NTFS Search wins**
   - WinRust's NTFS Search (`rs.exe` / `rs-launcher.exe`) remains the default search provider.
   - Windows Search (`WSearch`) stays disabled when `rust-search` is installed (unless the user explicitly keeps it on).
   - `third_party/smooth` does not manage or re-enable `WSearch`; its only `SearchHost` references are window-filter exclusions in `crates/platform/src/wins.rs`.

3. **Auto-Updates — `niyazstrange/WinRust` Releases only**
   - Smooth's built-in GitHub auto-updater is disabled via `[general] updates = false` in `%LOCALAPPDATA%\Smooth\config.toml`, written cleanly as the signed-in user by `src/install/smooth.rs` (and during trial mode in `src/install/trial.rs`), leaving `third_party/smooth` unmodified.
   - All updates come exclusively from `https://github.com/niyazstrange/WinRust/releases` (`RELEASE_BASE` in `common/src/install/updates.rs`).
   - Note: `update-key.pub` still contains the upstream Ed25519 public key until replaced with this fork's own signing keypair (`winrust-sign keygen`) for published manifests.

4. **Unknown collisions — pause and ask**
   - If a future upstream sync (from `HuhDept/WinRust` or `fursonek/smooth`) introduces a new overlap or conflict not covered by the rules above, **pause the PR and ask the repository owner** which repo to prioritize before merging.
