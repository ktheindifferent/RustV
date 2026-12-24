"""Verify the pinned engine export uses the reviewed dependency graph."""
from pathlib import Path
import subprocess
import sys
import tomllib
import tempfile
from unittest import TestCase

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import build_lantern
import vendor_sdk

repo = Path(sys.argv[1]).resolve()
build_lantern.REVISION = build_lantern.DEFAULT_REVISION
original = subprocess.check_output(
    ["git", "-C", repo, "show", f"{build_lantern.DEFAULT_REVISION}:Cargo.lock"]
)
# Only explicitly requested historical overrides may have their lock patched.
assert build_lantern.DEFAULT_REVISION not in build_lantern.LEGACY_LOCK_REVISIONS
with TestCase().assertRaisesRegex(RuntimeError, "unrecognized pinned"):
    build_lantern.update_legacy_lock(b"")

with tempfile.TemporaryDirectory() as temp:
    build_lantern.BUILD = Path(temp)
    build_lantern.SOURCE = Path(temp) / "source"
    build_lantern.export(repo)
    lock = build_lantern.SOURCE / "Cargo.lock"
    assert lock.read_bytes() == original
    vendor_sdk.require_graphics_pins(lock)
    # Alter a registry checksum without relying on Cargo's package order.
    package = next(p for p in tomllib.loads(original.decode())["package"] if "checksum" in p)
    checksum = package["checksum"].encode()
    replacement = (b"1" if checksum.startswith(b"0") else b"0") + checksum[1:]
    lock.write_bytes(original.replace(checksum, replacement, 1))
    with TestCase().assertRaisesRegex(RuntimeError, "graphics.lock"):
        vendor_sdk.require_graphics_pins(lock)
print("Verified the unmodified engine lock and mirrored graphics pins")
