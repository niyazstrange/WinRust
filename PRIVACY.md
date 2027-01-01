# Privacy policy

WinRust-Smooth is local-first. It has no project telemetry, usage analytics, advertising or automatic crash uploads. There is no WinRust-Smooth account. Some features use the network, including background checks described below.

## What stays on the PC

The shell processes shortcuts, search queries, file indexes, notifications and clipboard history on your PC. Smooth reads Windows notifications for alerts and login codes. Its clipboard history uses Windows account encryption. Exported files and images you save or share are ordinary files. You can turn off clipboard history and notification access. The project does not send these histories or your keystrokes to the maintainer.

## Connections that can happen automatically

- **Installer and WinRust updates.** Opening the x64 installer can request the latest release manifest from GitHub. On supported x64 installations, the separate WinRust updater defaults to enabled and can run an hourly scheduled check. To turn off scheduled checks, run `WinRust.exe autoupdate off` as administrator. Opening the installer or explicitly checking for updates can still contact GitHub. A check can occur even when the signed Stable update manifests are unavailable. The Developer channel also uses GitHub Actions and may require GitHub authentication for downloads.
- **Smooth updates.** This fork sets `[general] updates = false` on fresh installs and keeps that default across releases. Upgrades preserve existing settings. Smooth does not install updates automatically. A saved profile with checks enabled can still ask GitHub about upstream Smooth releases. Check **Smooth Settings → About → Look for new versions** to keep this off.
- **Optional classic topbar.** If Windows reports no internet access, this component may test connectivity by opening a TCP connection to `1.1.1.1` or `8.8.8.8` on port 443. The test sends no application payload.
- **Wi-Fi sign-in.** When Windows reports Wi-Fi without internet and you open the classic Wi-Fi panel or WinRust Settings network page, the app can request `http://www.msftconnecttest.com/connecttest.txt` to detect a captive portal. It keeps the redirect URL in memory.

## Connections you choose

Features can refresh in the background while enabled. Remove a configured source or turn off the feature to stop its refreshes.

| Feature | What the service receives |
| --- | --- |
| Weather | Typing a town sends the search text and language to [Open-Meteo](https://open-meteo.com/en/terms). Choosing a town or Windows location sends coordinates for forecasts and, if enabled, air quality. Remove the town to stop refreshes. Hiding the display alone does not remove the town. |
| Accounts and calendars | A configured GitHub username is used to fetch its public contributions page. Calendar providers receive requests to the private `.ics` URLs you supply. Treat those URLs as secrets. |
| AI usage limits | Local files are read locally. Custom HTTPS sources receive requests at the configured URLs. If you allow Smooth to run Claude Code or Codex, those clients can contact their providers using their own sign-ins. |
| Music | Lyrics lookups send artist, title and sometimes duration to [LRCLIB](https://lrclib.net). The optional Spotify video view can send track and artist searches and a region to [Apple](https://www.apple.com/legal/privacy/) and fetch matching previews. |
| Search, links and wallpaper | Web searches go to the selected search provider. Opening a link or fetching a wallpaper contacts the requested site or image host. |
| Sharing | Choosing the classic topbar upload action sends the selected image to [Litterbox](https://litterbox.catbox.moe/) for temporary hosting. Anyone with the resulting link may be able to view it. |
| Apps, mods and package updates | Store lists, blocklists, manifests and mods can come from GitHub. Installers may download from hosts named in manifests. Optional WinGet upgrades use configured package sources. Installed scripts and apps can make their own connections. Review their permissions and source before running them. |

Each service can see the connecting IP address, request details and normal network metadata. Its own privacy policy applies. See [GitHub's privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement), [Microsoft's privacy statement](https://privacy.microsoft.com/privacystatement), [Anthropic's privacy policy](https://www.anthropic.com/legal/privacy) and [OpenAI's privacy policy](https://openai.com/policies/privacy-policy/). Windows services, connected accounts and third-party software have their own settings.

For fork-specific privacy questions, contact [the maintainer](https://github.com/niyazstrange). For vulnerabilities in upstream WinRust, follow [SECURITY.md](SECURITY.md). Keep private URLs, access tokens and personal files out of public reports.
