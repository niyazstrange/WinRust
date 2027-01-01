# Code signing policy

**WinRust-Smooth releases are currently unsigned.** We are preparing an application for free open-source code signing. The project has no SignPath approval or certificate yet. Until approval and implementation, use the [SHA-256 verification instructions](README.md#security-antivirus--verification). A checksum cannot authenticate the publisher.

If approved, the following attribution will apply to releases signed through the program.

> Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/)

## Proposed scope

We are requesting Windows Authenticode signing for **only the official x64 `WinRust.exe` installer**. It must be built automatically from a reviewed public release tag in [niyazstrange/WinRust-Smooth](https://github.com/niyazstrange/WinRust-Smooth) by the [GitHub Actions release workflow](.github/workflows/release.yml). Local builds, pull request artifacts, untagged commits and developer builds are excluded. A manual workflow run alone does not qualify a build for signing.

This project is a public fork of [HuhDept/WinRust](https://github.com/HuhDept/WinRust). It bundles [fursonek/smooth](https://github.com/fursonek/smooth) from a [pinned submodule](third_party/smooth) with [numbered source patches](patches). The fork maintains the integration, installer and build scripts. No upstream binary, extracted program or ZIP will be signed separately under this application.

The [Foundation's terms](https://signpath.org/terms.html) require signed upstream builds and normally signed upstream branches for modified forks. The pinned [WinRust policy](https://github.com/HuhDept/WinRust/blob/71cfb18461d1bda6ab9caa4afd0b3b9c6dd28253/CODE_SIGNING.md) and [Smooth documentation](https://github.com/fursonek/smooth/blob/0b93af734ee2cc3ff02f89d10e24eb874bd22107/README.md#L177) both describe unsigned builds. We will seek explicit confirmation of eligibility for this installer before submitting any binary for signing.

## Team and approval

[**@niyazstrange**](https://github.com/niyazstrange) is the sole maintainer and holds all three roles. This is a single-person review process.

| Role | Maintainer | Responsibility |
| --- | --- | --- |
| Author (committer) | @niyazstrange | Maintains the code, patches and build scripts, and prepares release tags. |
| Reviewer | @niyazstrange | Reviews outside contributions, upstream changes, dependency changes and the release diff before release. |
| Approver | @niyazstrange | Checks the tag, source commit, workflow run, product version and artifact digest, then manually approves or rejects each signing request in SignPath. |

Multi-factor authentication (MFA/2FA) is required on both GitHub and SignPath. The maintainer must verify both accounts before signing is enabled. Every signing request requires manual approval, even for a rebuild of the same version.

## Release integrity

- The release workflow uses fresh, ephemeral GitHub-hosted runners. [Cargo builds](scripts/build-plugins.ps1) use committed lockfiles and `--locked`. Smooth patches apply in filename order and are reversed after the build. The workflow checks that `third_party/smooth` is clean.
- Windows properties must identify the product as **WinRust-Smooth**. File and product versions must match the release tag, with a zero fourth component. For example, both `0.5.5` and `v0.5.5` produce `0.5.5.0`. Builds outside the release workflow default to the Cargo package version. File properties alone cannot establish provenance. Before enabling signing, the signing configuration must enforce this identity and verify the tagged source and build provenance.
- Each release publishes `SHA256SUMS.txt` for the distributed installer and ZIP. Once signing is active, the checksums must be calculated **after** signing. Installer signing is separate from update manifest verification.

WinRust-Smooth is free and fully open source under [GPL-3.0-only](LICENSE-GPL-3.0). [Component licenses and attribution](LICENSE) are retained. Smooth runs separately and does not inject code into `explorer.exe`. Read the [privacy policy](PRIVACY.md), [installation warnings](README.md#install), [removal instructions](README.md#remove) and [upstream security reporting instructions](SECURITY.md).
