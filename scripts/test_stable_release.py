"""Test the Stable release preflight and signature preparation without production keys."""
import hashlib
from pathlib import Path
import tempfile
import unittest

import stable_release as sr

# RFC 8032 Section 7.1 test vector 2; public test data, never a production key.
SEED = "4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb"
PUB = "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c"


class StableReleaseTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.dist = self.root / "dist"
        self.dist.mkdir()
        (self.root / "Cargo.toml").write_text('[package]\nname = "plugin-launcher"\nversion = "0.9.1"\n', encoding="utf-8")
        (self.root / "update-key.pub").write_text(PUB + "\n", encoding="utf-8")
        (self.root / "dev-update-key.pub").write_text("\n", encoding="utf-8")
        (self.dist / "WinRust.exe").write_bytes(b"test launcher; not a real executable")

    def test_matches_tag_and_fork_key(self):
        self.assertEqual(sr.check_source(self.root, "v0.9.1"), PUB)
        for tag in ("0.9.1", "v0.4.1", "v0.9.0", "v0.9.2", "v0.09.1", "v0.9.1-beta"):
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                sr.check_source(self.root, tag)
        (self.root / "update-key.pub").write_text(sr.UPSTREAM_KEY)
        with self.assertRaises(ValueError):
            sr.check_source(self.root, "v0.9.1")
        (self.root / "update-key.pub").write_text(PUB)
        (self.root / "dev-update-key.pub").write_text(PUB)
        with self.assertRaises(ValueError):
            sr.check_source(self.root, "v0.9.1")

    def test_newer_comparison(self):
        sr.check_newer("v0.9.1", "0.4.0")
        sr.check_newer("v0.10.0", "v0.9.9")
        for latest in ("v0.9.1", "v1.0.0", "dev", ""):
            with self.subTest(latest=latest), self.assertRaises(ValueError):
                sr.check_newer("v0.9.1", latest)

    def test_signed_manifest_and_fail_closed(self):
        exe = self.dist / "WinRust.exe"
        manifest = self.dist / "manifest.txt"
        sig = self.dist / "manifest.sig"
        sr.sign_release(self.root, self.dist, "v0.9.1", SEED)
        digest = hashlib.sha256(exe.read_bytes()).hexdigest()
        self.assertEqual(manifest.read_bytes(), f"winrust-manifest 1\nversion v0.9.1\n{digest} WinRust.exe\n".encode("ascii"))
        self.assertRegex(sig.read_text(), r"^[0-9a-f]{128}\n$")
        with self.assertRaises(ValueError):
            sr.sign_release(self.root, self.dist, "v0.9.1", "00" * 32)
        self.assertFalse(sig.exists())
        with self.assertRaises(ValueError):
            sr.sign_release(self.root, self.dist, "v0.9.1", "")
        self.assertFalse(sig.exists())

    def test_missing_exe_refused(self):
        (self.dist / "WinRust.exe").unlink()
        with self.assertRaises(ValueError):
            sr.sign_release(self.root, self.dist, "v0.9.1", SEED)
        self.assertFalse((self.dist / "manifest.sig").exists())


if __name__ == "__main__":
    unittest.main()
