"""Prepare a signed Stable manifest for the WinRust-Smooth release workflow."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import tomllib

from dev_sign import sign_manifests_with_openssl

# 0.4.0 shipped with launcher version 0.9.0. Never advertise a downgrade to those clients.
LEGACY_VERSION = (0, 9, 0)
UPSTREAM_KEY = "2ffea97da86e818345b090cd5e3e13da95b39e8ef505266a60831aabb0ab1959"
KEY_ENV = "WINRUST_STABLE_SIGNING_KEY"
VERSION = re.compile(r"v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")


def version_tuple(tag):
    match = VERSION.fullmatch(tag)
    if not match:
        raise ValueError("Stable release tag must be vMAJOR.MINOR.PATCH")
    return tuple(map(int, match.groups()))


def check_source(root, tag):
    version = version_tuple(tag)
    if version <= LEGACY_VERSION:
        raise ValueError("Stable release must be newer than legacy launcher v0.9.0")
    package = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    if package["name"] != "plugin-launcher" or package["version"] != tag[1:]:
        raise ValueError("release tag must match the plugin-launcher Cargo.toml version")
    key = (root / "update-key.pub").read_text(encoding="utf-8").strip().lower()
    if not re.fullmatch(r"[0-9a-f]{64}", key) or key == UPSTREAM_KEY:
        raise ValueError("configure the fork-owned update-key.pub before a signed Stable release")
    dev_key = (root / "dev-update-key.pub").read_text(encoding="utf-8").strip().lower()
    if key == dev_key:
        raise ValueError("Stable and Developer signing keys must be distinct")
    return key


def check_newer(tag, latest):
    # The fork's legacy GitHub tags can omit the v prefix.
    latest = latest if latest.startswith("v") else "v" + latest
    if version_tuple(tag) <= version_tuple(latest):
        raise ValueError("Stable release tag must be newer than the latest published Stable release")


def sign_release(root, dist, tag, seed):
    manifest, sig = dist / "manifest.txt", dist / "manifest.sig"
    sig.unlink(missing_ok=True)
    key = check_source(root, tag)
    if not seed.strip():
        raise ValueError(f"configure the {KEY_ENV} environment secret")
    exe = dist / "WinRust.exe"
    if not exe.is_file() or not exe.stat().st_size:
        raise ValueError("missing or empty WinRust.exe")
    with exe.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    # Manifest includes the self-contained launcher, as scripts/release.ps1 does.
    manifest.write_bytes(f"winrust-manifest 1\nversion {tag}\n{digest} WinRust.exe\n".encode("ascii"))
    try:
        sign_manifests_with_openssl(seed, key, [(manifest, sig)])
    except (ValueError, RuntimeError) as error:
        sig.unlink(missing_ok=True)
        raise ValueError("Stable signing failed; check the fork public key and signing secret") from error
    if not re.fullmatch(r"[0-9a-f]{128}\n", sig.read_text(encoding="ascii")):
        raise ValueError("invalid Stable signature output")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("action", choices=["check-source", "sign", "check-newer"])
    ap.add_argument("tag")
    ap.add_argument("--latest")
    ap.add_argument("--dist", type=Path, default=Path("dist"))
    args = ap.parse_args()
    root = Path(__file__).resolve().parent.parent
    if args.action == "check-source":
        check_source(root, args.tag)
    elif args.action == "check-newer":
        if not args.latest:
            ap.error("--latest is required")
        check_newer(args.tag, args.latest)
    else:
        # Do not pass the private seed in argv or inherit it into OpenSSL's environment.
        sign_release(root, args.dist, args.tag, os.environ.pop(KEY_ENV, ""))


if __name__ == "__main__":
    main()
