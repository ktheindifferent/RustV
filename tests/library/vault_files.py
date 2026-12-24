# SPDX-License-Identifier: GPL-3.0-only
"""Check authenticated vault files across full SDK versions in both directions."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def check(writer, editor, folder):
    folder.mkdir(mode=0o700)
    vault = folder / "db"
    env = dict(os.environ, RUSTV_TEST_VAULT=str(vault), HOME=str(folder),
               XDG_DATA_HOME=str(folder), LOCALAPPDATA=str(folder), APPDATA=str(folder))

    def run(binary, action, fail=False):
        p = subprocess.run([binary, action], env=env, cwd=folder,
                           capture_output=True, text=True, timeout=60)
        assert (p.returncode != 0) == fail, (action, p)
        return p.stderr if fail else p.stdout.strip()

    assert run(writer, "first") == "2"
    path = vault / "entries"
    before = path.read_bytes()
    assert b"hello world" not in before
    run(editor, "next")
    assert run(writer, "read") == "agreed"
    assert run(editor, "read") == "agreed"
    after = path.read_bytes()
    assert after != before
    if os.name == "posix":
        magic = b"RustV vault v1\0"
        assert before.startswith(magic) and after.startswith(magic)
        assert path.stat().st_mode & 0o077 == 0
        master = folder / "rustv/vault/master.key"
        assert master.stat().st_size == 32 and master.stat().st_mode & 0o077 == 0
    # Twenty-two valid 64 KiB values exceed the budget after JSON escaping.
    assert "vault size limit exceeded" in run(editor, "full", True)
    assert path.read_bytes() == after
    # A failed update must not replace unreadable or unauthenticated data.
    for damaged in (b"", after[:42], after[:-1], before[:20] + after[20:]):
        if damaged == after:
            continue
        path.write_bytes(damaged)
        run(editor, "first", True)
        assert path.read_bytes() == damaged
    # Exercise the authentication tag and ciphertext of the Unix v1 format.
    if os.name == "posix":
        for index in (0, len(magic), len(magic) + 12, len(after) - 1):
            damaged = bytearray(after)
            damaged[index] ^= 1
            path.write_bytes(damaged)
            run(editor, "first", True)
            assert path.read_bytes() == damaged
    path.write_bytes(after)
    assert run(writer, "read") == "agreed"


def main(drivers):
    with tempfile.TemporaryDirectory(prefix="vault tests ", dir=ROOT / "build") as tmp:
        root = Path(tmp)
        programs = []
        for i, sdk in enumerate(drivers):
            program = root / (f"trial{i}.exe" if os.name == "nt" else f"trial{i}")
            subprocess.run([sdk, "build", "--sdk-only", ROOT / "tests/programs/storage/vault_files.rv", "-o", program],
                           cwd=ROOT, check=True, timeout=240)
            programs.append(program)
        for i, writer in enumerate(programs):
            for j, editor in enumerate(programs):
                check(writer, editor, root / f"pair{i}-{j}")
                print(f"Checked vault reads, rewrites, limits and failed writes for SDKs {i} and {j}")


if __name__ == "__main__":
    main([Path(s).resolve() for s in sys.argv[1:]] or [ROOT / "build/rustv2"])
