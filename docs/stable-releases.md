# Signed Stable releases (WinRust-Smooth)

The current `0.4.0` release is a manual-download release: it has checksums but no signed Stable manifest. Existing installations still trust the upstream key and may report launcher version `v0.9.0`; changing the GitHub tag alone cannot fix either problem.

## One-time owner setup and migration

1. Generate a **new fork-owned** Ed25519 Stable key using the existing `winrust-sign` tool in a trusted local checkout. In PowerShell, set `$env:WINRUST_SIGNING_KEY` to an unused, private file path outside the repository, then run:
   ```powershell
   cargo run --locked -p winrust-sign -- keygen update-key.pub
   ```
   Keep the resulting 64-hex private seed offline and backed up. Commit only the public `update-key.pub` after checking that it is the intended fork key. Do not reuse the upstream key or the separate Developer-channel key. The key generator refuses to overwrite an existing private key file.
2. In this repository's GitHub Settings → Environments, configure `stable-release` with an environment secret named `WINRUST_STABLE_SIGNING_KEY` containing the hex seed. Restrict releases to trusted tags/refs and enable environment approval where available; protect release tags from changes. Never paste the seed into a PR, chat, command-line argument, or build log.
3. Choose the next Stable version **strictly above v0.9.0** (e.g. `v0.9.1`); this is the minimum because older fork installers reported v0.9.0 internally. Set the root `Cargo.toml` package version to match the tag without the `v`, refresh the lockfile with Cargo, review and commit both. Do not lower the updater's rollback guard. If retaining a lower fork version sequence is essential, handle version-state migration as a separate reviewed change.
4. After publishing the first build with the new public key, existing clients require a **one-time manual upgrade** from the trusted fork release. Check build/release provenance and the published checksum before installing. An old client pinned to the upstream key cannot authenticate this new key automatically; do not bypass its signature checks. Verify the installed launcher reports the new version and that settings are preserved. Subsequent signed Stable updates can use the new key normally. Manifest signing is distinct from Windows Authenticode signing.

## Publish a future Stable release

- Merge the reviewed release workflow, public key and matching version/lockfile to the intended fork branch. Tag that exact commit with a new canonical `vMAJOR.MINOR.PATCH` tag and push the tag. The release workflow also supports a manual retry by dispatching with an **existing** tag, but never replaces a published release.
- The Windows build validates the tag, package version and public key before compiling. The protected Ubuntu publish job checks the commit/tag and existing Stable release version, verifies the downloaded artifact checksums and uses system OpenSSL (via the existing signing helper) to sign precisely the manifest covering the final installer bytes. The signer verifies that the private key derives the committed public key and verifies the generated signature.
- GitHub receives `WinRust.exe`, `WinRust-exes.zip`, `SHA256SUMS.txt`, `manifest.txt` and `manifest.sig` together. A missing/mismatched key, bad version, changed tag or signing failure aborts publication; it does not publish an unsigned release or replace old assets. The older upstream-oriented `scripts/release.ps1` is not the fork publication route.
- See the workflow result and release assets before calling the first signed release ready. Test the first manual migration and a subsequent signed update in a disposable Windows x64 environment before relying on unattended updates. The previous published release is not modified by this workflow change.
