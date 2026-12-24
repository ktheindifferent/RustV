# SPDX-License-Identifier: GPL-3.0-only
"""Check GNU tar compatibility and publication through the SDK archive API."""
import io
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

from module_examples import ROOT, STAGES, SUFFIX


def unpack(file):
    return subprocess.check_output(["zstd", "-qdc", file], timeout=30)


def verify(work):
    assert (work / "previous").read_bytes() == b"keep"
    assert {p.name for p in work.iterdir()} == {"previous", "out"}
    out = work / "out"
    assert {p.name for p in out.iterdir()} == {"empty.tar.zst", "entries.tar.zst"}
    assert unpack(out / "empty.tar.zst") == bytes(1024)
    path = out / "entries.tar.zst"
    if os.name == "posix":
        assert path.stat().st_mode & 0o777 == 0o640
    data = unpack(path)
    expected = ["d/a", "x" * 100, "z" * 99 + "é/leaf", "binary", "d/read", "l" * 101]
    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        assert archive.getnames() == expected
        entries = archive.getmembers()
        assert [m.mode for m in entries] == [0o644, 0o600, 0o755, 0o400, 0o777, 0o777]
        assert all(m.uid == m.gid == m.mtime == 0 for m in entries)
        assert [archive.extractfile(m).read() for m in entries[:4]] == [
            b"hello", b"", b"a" * 512, b"b" * 511 + b"xy"]
        assert all(m.issym() for m in entries[4:])
        assert [m.linkname for m in entries[4:]] == ["../binary", "p" * 511]
        assert data[archive.offset:] == bytes(1024)
    return path.read_bytes()


with tempfile.TemporaryDirectory(prefix="tar writer ") as folder:
    root = Path(folder)
    work = root / "files"
    work.mkdir()
    (work / "previous").write_bytes(b"keep")
    app = root / ("writer" + SUFFIX)
    baseline = None
    for driver in STAGES:
        subprocess.run([driver, "build", ROOT / "tests/programs/formats/archive_writer.rv", "-o", app],
                       cwd=root, check=True, timeout=180)
        for _ in range(2):
            mask = os.umask(0o022)
            try:
                subprocess.run([app], cwd=work, check=True, timeout=30)
            finally:
                os.umask(mask)
            data = verify(work)
            if baseline is None:
                baseline = data
            assert data == baseline

print("GNU tar headers, long paths, links, padding and staged publication passed")
