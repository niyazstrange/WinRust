# Fork feature inventory

Release snapshot: **[0.5.5](https://github.com/niyazstrange/WinRust-Smooth/releases/tag/0.5.5)** (1 January 2027), commit [`66846f0`](https://github.com/niyazstrange/WinRust-Smooth/commit/66846f02e126405dd6396c036015f19c735b78f4).

This is the combined WinRust-Smooth distribution, with WinRust source based on [`71cfb18`](https://github.com/HuhDept/WinRust/commit/71cfb18461d1bda6ab9caa4afd0b3b9c6dd28253) and Smooth pinned to [v0.7.1 / `0b93af7`](https://github.com/fursonek/smooth/releases/tag/v0.7.1). All 28 fork patches were retained at that sync. The list describes the fork's maintained differences and integrations at those bases, not a guarantee that an individual idea is absent from every newer upstream revision.

## Smooth patch stack

| Patches | Fork-maintained behavior |
| --- | --- |
| [0001](../patches/0001-smooth-ntfs-search.patch), [0006](../patches/0006-start-auto-focus.patch), [0010](../patches/0010-start-search-groups.patch), [0012](../patches/0012-start-windows-settings.patch) | WinRust NTFS Start file results and fallback, immediate search focus, result grouping and Windows Settings search |
| [0002](../patches/0002-scroll-app-volume.patch), [0004](../patches/0004-center-pill-hover.patch), [0014](../patches/0014-split-chip-media-hover.patch) | Per-app wheel volume, inline result badge and media hover handoff |
| [0003](../patches/0003-call-msg-pill.patch), [0025](../patches/0025-whatsapp-alerts.patch) | Local call/message cards, WhatsApp call routing, Home history and supported action handoffs |
| [0005](../patches/0005-adaptive-light-glass.patch), [0015](../patches/0015-live-frosted-glass.patch), [0021](../patches/0021-checked-glass-effects.patch), [0022](../patches/0022-low-tint-contrast.patch), [0023](../patches/0023-desktop-sync.patch) | Adaptive tints, frosted-glass renderer fallbacks, low-tint contrast, Windows appearance/desktop synchronization |
| [0007](../patches/0007-bar-icon-sizing.patch), [0019](../patches/0019-start-icon-size.patch) | Independent taskbar and Start sizing, with DPI-aware rendering |
| [0008](../patches/0008-split-chip-pill.patch), [0016](../patches/0016-split-chip-rest-modes.patch), [0027](../patches/0027-now-bar.patch) | Optional Split Chip and Now Bar, rest modes, activity switching, media, local brief and Catch up |
| [0009](../patches/0009-explorer-session-pins.patch), [0028](../patches/0028-appbar-work-area.patch) | Rust Explorer session pins and work-area recovery |
| [0011](../patches/0011-home-scroll.patch) | Scrollable Home and readable calendar content |
| [0013](../patches/0013-screen-clip-hotkey.patch), [0020](../patches/0020-snip-keep-popups.patch) | Screenshot hotkey fallback and visible panels during capture |
| [0017](../patches/0017-brightness-pill.patch), [0018](../patches/0018-clipboard-paste-history.patch) | Event-based brightness feedback and clipboard-history timestamp preservation |
| [0024](../patches/0024-focus-sessions.patch) | Windows Focus session controls and state sync |
| [0026](../patches/0026-compact-power-pill.patch) | Desktop-only Alt+F4 power pill, four actions and cancellation logic |

See the [patch audit and Smooth sync](https://github.com/niyazstrange/WinRust-Smooth/pull/32) for exact refresh decisions. The build applies these numbered patches in order to the pinned Smooth submodule and reverses them during cleanup.

## WinRust and installer integrations

The fork also maintains changes outside the Smooth submodule. See [PR #33](https://github.com/niyazstrange/WinRust-Smooth/pull/33) for the current upstream import and conflict decisions:

- Smooth selected by default on Windows x64; classic Topbar is optional on x64 and retained on ARM64.
- Preview and first-install launch ordering; preserve saved preferences and taskbar recovery without opening an unwanted stock Explorer Home window.
- WinRust NTFS Search, Rust Explorer file reveal/pin grouping, RDP drive discovery, and desktop-user Task Manager and Explorer launch behavior.
- Native WinRust Explorer, Settings and Task Manager appearance preferences update live. Explicit app palettes can remain independent.
- Windows build/release pipeline with ordered patch handling, separate upstream baselines and fork-specific release URLs. No upstream release is treated as a fork installer.

## Design and release history

| Change | Evidence |
| --- | --- |
| NTFS Start integration, Dark Glass defaults, volume and call/message controls | [#9](https://github.com/niyazstrange/WinRust-Smooth/pull/9), [#10](https://github.com/niyazstrange/WinRust-Smooth/pull/10) |
| Start, sizing and Split Chip | [#16](https://github.com/niyazstrange/WinRust-Smooth/pull/16) |
| Glass, rest modes, installer, brightness and clipboard refinements | [#23](https://github.com/niyazstrange/WinRust-Smooth/pull/23), [#24](https://github.com/niyazstrange/WinRust-Smooth/pull/24) |
| Global appearance sync and low-tint contrast, Focus and WhatsApp | [#26](https://github.com/niyazstrange/WinRust-Smooth/pull/26), [#27](https://github.com/niyazstrange/WinRust-Smooth/pull/27) |
| Now Bar and compact desktop Alt+F4 | [#28](https://github.com/niyazstrange/WinRust-Smooth/pull/28) |
| AppBar, call detection, Catch up and power pill polish | [#30](https://github.com/niyazstrange/WinRust-Smooth/pull/30), [#31](https://github.com/niyazstrange/WinRust-Smooth/pull/31) |
| Smooth v0.7.1, Sign out and WinRust sync | [#32](https://github.com/niyazstrange/WinRust-Smooth/pull/32), [#33](https://github.com/niyazstrange/WinRust-Smooth/pull/33) |

## Verification and limitations

The [release commit's native Windows CI](https://github.com/niyazstrange/WinRust-Smooth/actions/runs/53115966610) passed on x64 and ARM64. Smooth is built as the x64 default; the ARM64 build uses classic Topbar. The published 0.5.5 installer is x64. This does not establish that every customization works interactively on a particular Windows installation.

For a Windows 11 x64 smoke test, use a disposable test environment where possible. Verify the theme/opacity/accent and transparency settings, existing user preferences after upgrade, Start file search, Explorer work area, media and notification behavior, and desktop Alt+F4 cancellation. Use real hardware for brightness keys and compatible apps for call and Focus tests. Notification access, Windows features, accessibility settings and underlying app APIs can affect behavior.

The Stable updater signing and version migration in [PR #17](https://github.com/niyazstrange/WinRust-Smooth/pull/17) is separate from this release; 0.5.5 has checksum assets but no signed Stable manifests. Use the manual download route until signed updates are verified.

[Return to the main project overview](../README.md)
