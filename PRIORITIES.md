# Collision & Priority Rules

This repository (`niyazstrange/WinRust-Smooth`) is a personal **GPL-3.0** mashup fork combining **WinRust** (`HuhDept/WinRust`) with **Smooth** (`fursonek/smooth`, pinned as a git submodule at `third_party/smooth`). When features overlap between upstream repos, apply these rules:

1. **Taskbar / Shell UI — `fursonek/smooth` wins on x64**
   - `smooth.exe` is built from `third_party/smooth` and installed as the default bar on Windows x64.
   - WinRust's `topbar.exe` remains a dormant optional fallback (selectable via the taskbar gear panel in the installer) and the active fallback on ARM64 (where Smooth is skipped).
   - `reshell.exe` is not started in Smooth mode so its watchdog does not conflict with Smooth's own detached `--guard`/`--watch` process.
   - When `rust-explorer` or `rust-explorer-app` is installed, the pinned File Explorer taskbar shortcut (`File Explorer.lnk`, backed up byte-for-byte first) and any custom `[bar] pins` entry in Smooth's `config.toml` are retargeted to `rust-explorer.exe` / `rs-files.exe`, and restored cleanly on uninstall.

2. **File Search — WinRust NTFS Search wins**
   - WinRust's NTFS Search (`rs.exe` / `rs-launcher.exe`) remains the default search provider, with a Start Menu shortcut (`WinRust Search`) and `Alt+Space` hotkey.
   - Windows Search (`WSearch`) stays disabled when `rust-search` is installed (unless the user explicitly keeps it on).
   - On `main` (after PR #9), the installer keeps Smooth's `[search] files` enabled when `rust-search` is installed, even with `WSearch` off. Smooth Start queries the WinRust NTFS index via its per-drive named pipes; if `rs.exe` is absent, Smooth falls back to its original Windows Search provider.
   - `rs-launcher` yields `Win+S`/`Win+R` while `smooth.exe` is running so Smooth owns `Win`, `Win+V`, `Alt+Tab`, and `Win+S` without conflict. `Win+Shift+S` stays with Windows.
   - `third_party/smooth` does not manage or re-enable `WSearch`; its only `SearchHost` references are window-filter exclusions in `crates/platform/src/wins.rs`.

3. **Auto-Updates — `niyazstrange/WinRust-Smooth` Releases only**
   - On a fresh profile, the installer disables Smooth's built-in GitHub auto-updater via `[general] updates = false` in `%LOCALAPPDATA%\Smooth\config.toml`, written reliably (with profile fallbacks, read-back verification, and `install.log` output) by `src/install/smooth.rs` and `src/install/trial.rs`, leaving `third_party/smooth` unmodified. Upgrades preserve existing profile preferences.
   - All updates come exclusively from `https://github.com/niyazstrange/WinRust-Smooth/releases` (`RELEASE_BASE` in `common/src/install/updates.rs`).
   - Stable manifests must be signed with a fork-owned Ed25519 key matching `update-key.pub`. The current upstream key must be replaced by the owner before the first signed release; existing clients require a one-time manual upgrade. See [signed Stable releases](docs/stable-releases.md).

4. **Unknown collisions — pause and ask**
   - If a future upstream sync (from `HuhDept/WinRust` or `fursonek/smooth`) introduces a new overlap or conflict not covered by the rules above, **pause the PR and ask the repository owner** which repo to prioritize before merging.
