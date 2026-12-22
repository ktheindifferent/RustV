# SPDX-License-Identifier: GPL-3.0-only
"""Check csv-index interoperability, timestamps, invalid files and failed writes."""
import os
import struct
import subprocess
import tempfile
from pathlib import Path

from module_examples import ROOT, STAGES, SUFFIX


def packed(*words):
    return struct.pack(f">{len(words)}Q", *words)


def check_age(app, work):
    data, index = work / "stamp.csv", work / "stamp.idx"
    data.write_bytes(b"id\n1\n")
    index.write_bytes(packed(0, 3, 2))
    base = 1_600_000_000_000_000_000
    pairs = [(base, base), (base + 1, base), (base, base + 100),
             (base + 100, base), (base, base + 2_000_000_000), (base + 2_000_000_000, base),
             (-1, 0), (0, -1), (-100, -100), (-100, -200), (-200, -100),
             (-1, -2_000_000_000), (-2_000_000_000, -1)]
    for source, saved in pairs:
        try:
            os.utime(data, ns=(base, source))
            os.utime(index, ns=(base, saved))
        except (OSError, OverflowError, ValueError):
            if min(source, saved) < 0:  # Some filesystems reject pre-epoch times.
                continue
            raise
        # Check the precision actually stored by this filesystem.
        stale = data.stat().st_mtime_ns > index.stat().st_mtime_ns
        subprocess.run([app, "stale" if stale else "fresh"], cwd=work, check=True, timeout=30)


with tempfile.TemporaryDirectory() as directory:
    work = Path(directory)
    data = bytearray(b"id,note\n")
    offsets = [0]
    for i in range(4096):
        offsets.append(len(data))
        data.extend(str(i).encode() + (b',"line\nbreak"\n' if i % 3 == 0 else b",\xff\n"))
    (work / "events.csv").write_bytes(data)
    (work / "empty.csv").write_bytes(b"")
    (work / "bad.csv").write_bytes(b"id,note\n1,ok\n2\n")
    expected = packed(*offsets, len(offsets))
    (work / "previous.idx").write_bytes(expected)
    (work / "truncated.idx").write_bytes(b"abc")
    (work / "misaligned.idx").write_bytes(b"x" + expected)
    (work / "huge.idx").write_bytes(packed(1 << 61))
    (work / "wrong.idx").write_bytes(packed(0, 0, 1))
    (work / "outside.idx").write_bytes(packed(0, len(data), 2))
    for driver in STAGES:
        app = work / ("check-index" + SUFFIX)
        subprocess.run([driver, "build", ROOT / "tests/csv_index.rv", "-o", app], check=True)
        subprocess.run([app], cwd=work, check=True, timeout=30)
        assert (work / "current.idx").read_bytes() == expected
        assert (work / "raw.idx").read_bytes() == expected
        assert (work / "empty.idx").read_bytes() == packed(0)
        check_age(app, work)
print("CSV offsets, header modes, timestamps, binary and multiline rows, invalid indexes and failed writes passed")
