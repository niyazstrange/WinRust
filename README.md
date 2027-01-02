<h1 align="center">WinRust-Smooth</h1>

<p align="center"><b>WinRust's native Windows tools. Smooth's modern desktop shell. One integrated installer.</b><br>
A maintained fork combining two Rust projects with its own appearance sync, taskbar, search and desktop customizations.</p>

<p align="center">
  <a href="https://github.com/niyazstrange/WinRust-Smooth/releases/latest"><img src="https://img.shields.io/github/v/release/niyazstrange/WinRust-Smooth?style=for-the-badge&logo=github&label=release&color=0078D4" alt="Latest fork release"></a>
  <a href="https://github.com/niyazstrange/WinRust-Smooth/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/niyazstrange/WinRust-Smooth/build.yml?branch=main&style=for-the-badge&label=Windows%20build" alt="Fork Windows build"></a>
  <a href="https://github.com/niyazstrange/WinRust-Smooth/releases"><img src="https://img.shields.io/github/downloads/niyazstrange/WinRust-Smooth/total?style=for-the-badge&label=downloads" alt="Fork downloads"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/combined%20distribution-GPL--3.0--only-555?style=for-the-badge" alt="GPL-3.0-only"></a>
</p>

<p align="center">
  <a href="https://github.com/niyazstrange/WinRust-Smooth/releases/latest"><b>Download WinRust-Smooth</b></a> ·
  <a href="#fork-customizations">Features</a> ·
  <a href="#install">Install</a> ·
  <a href="#upstream-sync">Upstream sync</a> ·
  <a href="https://github.com/niyazstrange/WinRust-Smooth/issues">Issues</a>
</p>
<p align="center"><b>English</b> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a> · <a href="README.ja.md">日本語</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文（台灣）</a> · <a href="README.ko.md">한국어</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.de.md">Deutsch</a></p>

## Current release

**[0.5.5](https://github.com/niyazstrange/WinRust-Smooth/releases/tag/0.5.5)** · 1 January 2027 · release snapshot

| Layer | Included in 0.5.5 |
| --- | --- |
| WinRust base | [HuhDept/WinRust `71cfb18`](https://github.com/HuhDept/WinRust/commit/71cfb18461d1bda6ab9caa4afd0b3b9c6dd28253), plus the fork's integration changes and a test ownership backport |
| Smooth base | [fursonek/smooth v0.7.1](https://github.com/fursonek/smooth/releases/tag/v0.7.1) at [`0b93af7`](https://github.com/fursonek/smooth/commit/0b93af734ee2cc3ff02f89d10e24eb874bd22107) |
| Fork customizations | 28 maintained Smooth patches, plus native WinRust/installer integration |
| Build | [Windows x64 and ARM64 CI](https://github.com/niyazstrange/WinRust-Smooth/actions/runs/53115966610) passed on release commit `66846f0`; interactive desktop behavior still needs real-device testing |
| Installer | `WinRust.exe` (x64 release); classic WinRust topbar remains an optional fallback on x64 and the default fallback on ARM64 builds |

The combined release number is independent of either upstream's version. See the [latest release](https://github.com/niyazstrange/WinRust-Smooth/releases/latest) and [full changelog](https://github.com/niyazstrange/WinRust-Smooth/compare/0.5.2...0.5.5) for newer history. The 0.5.5 release includes the two upstream syncs, the four-action desktop power pill (including Sign out) and the prior global appearance and Now Bar changes. A successful ARM64 build is not an ARM64 Smooth installer release.

<a name="why-winrust"></a>
## What makes this fork different?

This is not just WinRust with a different taskbar, nor just a redistribution of Smooth. The two projects are integrated so their features work together, with one Windows installer and preservation of personal settings during upgrades.

| WinRust provides | Smooth provides | WinRust-Smooth integrates |
| --- | --- | --- |
| Rust Explorer, NTFS search, Task Manager, disk tools, WinRust Settings and plugin installer | Taskbar, Start, Home, Quick Settings, clipboard, window switching and media/notification UI | Shared desktop appearance, native search and Explorer handoffs, integrated app/pill controls, fork-specific shell behaviors and installer defaults |

Smooth is the default taskbar on Windows x64. WinRust's original `topbar.exe` remains available as a fallback. The underlying WinRust source files and Smooth submodule are intentionally present because they are the actual components built into this distribution.

## Fork customizations

These are the integration and customization families maintained by the fork against the upstream revisions above. Some underlying functionality comes from upstream; the combined behavior, patch stack and defaults are what distinguish this distribution.

### Global desktop appearance sync

- **Unified Light, Dark and Like Windows:** Smooth and the native WinRust apps follow Windows appearance changes. An explicit Light/Dark selection in Smooth can update both Windows app and system theme settings.
- **Frosted glass and accent:** shared tint behavior across the bar, Start, popups, Rust Explorer, Task Manager and WinRust Settings, with improved low-tint readability and fallback to wallpaper or opaque surfaces when live effects are unavailable. Explorer's native file list remains opaque.
- **Windows preferences:** follow accent, reduced motion, transparency, relevant language and calendar settings, text scaling and power-plan state where supported. Explicit custom styles and saved choices remain available; accessibility settings take precedence.

### Start, search and Explorer

- Start focuses search immediately and uses WinRust's fast NTFS index for files, with app-first grouping, Windows Settings search and Windows Search fallback when rust-search is absent.
- Reveal results in Rust Explorer where installed; group its windows under the pinned taskbar icon, launch normal-user sessions and support discovered RDP redirected drives.
- Separate taskbar and Start icon sizing controls, DPI-aware scaling, and keyboard handling for Windows 11-style workflows.

### Now Bar, Split Chip and desktop controls

- Optional **Split Chip / Now Bar** with a clock, greeting/rest content, album art, media controls, Focus sessions, charging feedback and prioritised calls or notifications. The clock opens Home.
- Scroll or swipe over the left side of the Now Bar to switch cards. A raised edge signals a stack. One card springs back, even when it shows Music. Tune mouse and trackpad sensitivity in **Smooth Settings → Now Bar**.
- Hover over Music and scroll **inside the player bubble** to change volume by 5%. A fading fill behind the title shows the level. You can turn it off. Scrolling a running app icon still adjusts that app’s volume.
- Calls stay in front. Plugging in a charger, the last 10 seconds of a timer and other priority events can briefly bring a card forward. Switch cards yourself to cancel the automatic return.
- WhatsApp call/message alerts, Home notification history and **Catch up** for missed alerts. Actions use supported Windows/app handoffs; notification permission and app behavior determine availability.
- Desktop-only **Alt+F4** glass power pill with Shut down, Restart, Sleep and Sign out. Destructive session/power actions have a cancellable countdown; regular app-window Alt+F4 stays unchanged.
- Clipboard history retains timestamps on paste, screenshot shortcuts preserve open panels for capture, and taskbar work-area recovery keeps maximized windows above the bar.

### Setup and customization

- Smooth defaults to the x64 shell; classic Topbar is still selectable. Installer preview, first-launch ordering and recovery avoid unwanted Explorer Home popups.
- Keep existing appearance, Compact/Split Chip, size and other user preferences on upgrade. Fill missing defaults rather than resetting choices.
- Global appearance and taskbar integration are developed as part of the combined fork, not as changes to the upstream repositories.

[See the complete fork feature/patch inventory](docs/fork-features.md) with proof links and what still needs Windows testing.

## Install

> [!WARNING]
> This is a Windows shell replacement, not an ordinary theme. Depending on the selected components it may change the Windows taskbar, Explorer, Search and system settings. Try on a disposable VM or spare machine first. Keep important work backed up, review the installer choices, and do not bypass UAC or antivirus protection.

1. Download `WinRust.exe` from **[this fork's GitHub Releases](https://github.com/niyazstrange/WinRust-Smooth/releases/latest)**, not from either upstream release page.
2. [Verify the installer](#security-antivirus--verification) against the `SHA256SUMS.txt` file from the same release.
3. Run the installer, review the requested administrator prompt and choose the components you want. On x64, Smooth is the default bar; select the classic WinRust bar if preferred.
4. If available on a fresh install, use the installer’s 15-minute trial before replacing the shell.

For **manual updates**, download the new installer from the same release page and use its Update option. Preserve your existing settings. **Stable automatic updates are not yet operational for the 0.5.5 release:** the signed updater manifests are not published. The ongoing [signed-update work](https://github.com/niyazstrange/WinRust-Smooth/pull/17) is separate. Do not disable verification; use manual downloads until the fork's signing and trust migration is complete.

## Security, Antivirus & Verification

**Official builds are currently unsigned.** Windows SmartScreen may warn that the publisher is unknown or that the installer has little download history. Review the [Code signing policy](CODE_SIGNING_POLICY.md) and [Privacy policy](PRIVACY.md) before installing.

### Antivirus warnings

Bitdefender and other antivirus tools may flag `WinRust.exe` because the installer is unsigned, unpacks several programs and changes which shell starts at sign-in. These actions can trigger a false positive. Smooth is fully open source under [GPL-3.0](LICENSE-GPL-3.0) and does not inject code into `explorer.exe`.

Download `SHA256SUMS.txt` from the same release as `WinRust.exe`. Open PowerShell in the download folder and run this command.

```powershell
Get-FileHash .\WinRust.exe -Algorithm SHA256
```

Compare the full hash with the `WinRust.exe` entry in `SHA256SUMS.txt`. **If they differ, do not run the installer.** A match confirms the file matches the published checksum. It does not guarantee safety.

If your antivirus quarantines a file, keep protection enabled and investigate the detection. Review [SECURITY.md](SECURITY.md), the build provenance and the inherited [code signing policy](CODE_SIGNING.md). You can submit a suspected false positive to the antivirus vendor for review.

## Remove

Use **Remove WinRust** in the installer or WinRust in Windows Installed apps to remove the installed components. The installer is designed to restore settings it recorded, though older installations can only restore what they saved. If the shell is unavailable, open Task Manager with Ctrl+Alt+Del and run `explorer.exe` to recover the desktop before troubleshooting. See the [inherited component reference](https://github.com/niyazstrange/WinRust-Smooth/blob/66846f02e126405dd6396c036015f19c735b78f4/README.md#remove) for additional context.

## Upstream sync

This fork tracks **both** upstream projects:

- **[HuhDept/WinRust](https://github.com/HuhDept/WinRust):** imported source baseline recorded in [`.github/winrust-base`](.github/winrust-base).
- **[fursonek/smooth](https://github.com/fursonek/smooth):** pinned Git submodule at [`third_party/smooth`](third_party/smooth). Fork changes are maintained in [`patches/`](patches) and applied in order during builds, then reversed so the upstream checkout stays clean.

The [upstream-sync workflow](.github/workflows/upstream-sync.yml) checks both sources every Monday at 03:30 UTC and can also run manually. It opens pull requests for review and reuses an open conflict report when a merge fails. Changes to `main` require a separate merge. [PRIORITIES.md](PRIORITIES.md) defines which component wins when functions overlap and when a maintainer decision is required. See [Smooth sync #32](https://github.com/niyazstrange/WinRust-Smooth/pull/32) and [WinRust sync #33](https://github.com/niyazstrange/WinRust-Smooth/pull/33) for the 0.5.5 bases. This snapshot does not claim the upstream repositories are frozen or that every patch is absent from newer upstream commits.

<a name="what-gets-installed"></a>
## Repository layout

| Path | Purpose |
| --- | --- |
| `src/`, `common/`, `plugins/`, `ReShell/` | Native WinRust installer, shared code and components, including fork integration |
| `third_party/smooth/` | Pinned Smooth upstream source |
| `patches/` | Ordered fork customization stack |
| `scripts/`, `payload.txt` | Build, testing and embedded installer payload |
| `.github/` | Windows build/release checks, dual-upstream sync and its recorded baseline |
| `docs/`, `locales/` | Development references, historical upstream screenshots and language resources |

The original detailed WinRust component documentation, styles, screenshots and benchmark measurements are available as a [historical reference](https://github.com/niyazstrange/WinRust-Smooth/blob/66846f02e126405dd6396c036015f19c735b78f4/README.md). Those figures and images describe the inherited WinRust baseline, not measured results or current screenshots for this combined fork.

## For developers

Clone with submodules and build on Windows with the repository's Rust toolchain and PowerShell:

```powershell
git clone --recurse-submodules https://github.com/niyazstrange/WinRust-Smooth.git
cd WinRust-Smooth
powershell -File scripts\build-all.ps1
powershell -File scripts\check.ps1
```

The shared build script produces the embedded installer at `target/release/plugin-launcher.exe`. See [AGENTS.md](AGENTS.md), [architecture](docs/agents/architecture.md), [build and test](docs/agents/build-and-test.md) and [patch inventory](docs/fork-features.md). Keep source and release changes separate and use [fork Actions](https://github.com/niyazstrange/WinRust-Smooth/actions) for CI artifacts. Test actual installation and shell behavior on a suitable Windows system; compilation and automated tests alone do not prove UI behavior.

<a name="how-the-pieces-fit"></a>
<a name="layout"></a>
<a name="adding-a-language"></a>
<a name="build"></a>
<a name="background-load"></a>
<a name="benchmark"></a>
<a name="styles"></a>
<a name="see-it"></a>
<a name="command-line"></a>
<a name="native-desktop-compatibility"></a>
<a name="adding-a-plugin"></a>
<a name="winrust-store"></a>
For the existing WinRust component, command-line, style, store and developer details, see the [historical component reference](https://github.com/niyazstrange/WinRust-Smooth/blob/66846f02e126405dd6396c036015f19c735b78f4/README.md) and current [developer documentation](docs/agents/build-and-test.md). For a complete component inventory, review the installer before making changes.

<a name="community"></a>
<a name="contributors"></a>
<a name="star-history"></a>
## Community and contributions

[Report fork bugs or suggest features](https://github.com/niyazstrange/WinRust-Smooth/issues) · [Contributing](CONTRIBUTING.md) · [Fork releases](https://github.com/niyazstrange/WinRust-Smooth/releases)

When reporting an issue, include the WinRust-Smooth release or commit, Windows version, architecture, selected shell, and reproducible steps. Redact personal data from any logs. The upstream communities remain the right places for bugs reproduced in unmodified upstream builds.

<a name="credits--acknowledgments"></a>
<a name="license"></a>
## Credits and license

- **[HuhDept/WinRust](https://github.com/HuhDept/WinRust)** and its contributors: the native Rust Windows components and original installer (MIT OR Apache-2.0, Copyright (c) 2026 Lemxy and WinRust contributors).
- **[fursonek/smooth](https://github.com/fursonek/smooth)** and its contributors: the Smooth shell (GPL-3.0-only; some sub-crates also offer MIT/Apache-2.0).
- **[niyazstrange/WinRust-Smooth](https://github.com/niyazstrange/WinRust-Smooth)**: the combined distribution, integration, preservation rules and fork-specific patch stack.

The combined distribution is **[GPL-3.0-only](LICENSE-GPL-3.0)**. Original component licenses are retained: [MIT](LICENSE-MIT), [Apache-2.0](LICENSE-APACHE) and [full attribution](LICENSE). See also [contributors](CONTRIBUTORS.md) and the inherited [AI training notice](ANTHROPIC-AI-TRAINING-REFUSAL.md).

