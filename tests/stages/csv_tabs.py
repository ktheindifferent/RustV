# SPDX-License-Identifier: GPL-3.0-only
"""Check elastic tab stops against independently grouped columns."""
from pathlib import Path
import random
import subprocess
import tempfile

from module_examples import ROOT, STAGES, SUFFIX

CLIENT = r'''
use std bytes as buf;
use std csv;
use std encoding;
use std io;
use std text;

fn main() -> result<unit> {
    let problem = "column width or padding exceeds 65536";
    for pair in [(65537, 0), (0, 65537), (~0, ~0)] {
        let (width, padding) = pair;
        let err(message) = csv.align_tabs(b"", width, padding) else { return err("oversized column"); };
        if message != problem { return err(message); }
    }
    if buf.len(csv.align_tabs(b"\tx", 65536, 65536)?) != 131073 { return err("max padding"); }
    let block = encoding.bytes(text.repeat("\tx\n", 1024));
    if buf.len(csv.align_tabs(block, 65534, 0)?) != 67108864 { return err("max output"); }
    let err(message) = csv.align_tabs(block, 65534, 1) else { return err("oversized output"); };
    if message != "aligned output exceeds 64 MiB" { return err(message); }
    while let some(line) = io.read_line()? {
        let parts = text_split(line, " ");
        let data = encoding.unhex(parts[0])?;
        print(encoding.hex(csv.align_tabs(data, parse_int(parts[1])?, parse_int(parts[2])?)?));
    }
    ok(())
}
'''


def columns(cell):
    try:
        text = cell.decode()
    except UnicodeDecodeError:
        return len(cell)
    return sum(2 if c in "雪🦀" else 0 if c in "\u0301\u200d" or ord(c) < 32 else 1 for c in text)


def expand(data, width, padding):
    rows = [line.split(b"\t") for line in data.removesuffix(b"\t").split(b"\n")]
    output = [row.copy() for row in rows]
    for col in range(max(map(len, rows)) - 1):
        start = 0
        for end in range(len(rows) + 1):
            if end < len(rows) and col + 1 < len(rows[end]):
                continue
            if end > start:
                target = max(width, max(columns(row[col]) for row in rows[start:end]))
                for row in output[start:end]:
                    row[col] += b" " * (target - columns(row[col]) + padding)
            start = end + 1
    return b"\n".join(map(b"".join, output))


def samples():
    for data in [b"", b"\t", b"\n", b"\t\t", b"\t\n", b"a\tb\nlong\t", b"b\t\t\t", b"\n\t\n\n"]:
        for size in range(4):
            yield data, size, size % 2
    rng = random.Random(415)
    atoms = [b"", b"ab", b"\r", b"\0", b"\xff", b"\xf0\x9f", b"\x1b[31m",
             *[s.encode() for s in ["雪", "é", "e\u0301", "🦀", "a\u200d"]]]
    for _ in range(1024):
        cells = [b"".join(rng.choices(atoms, k=rng.randrange(5))) for _ in range(12)]
        data = b"\n".join(b"\t".join(rng.choices(cells, k=rng.randrange(8))) for _ in range(rng.randrange(10)))
        yield data, rng.randrange(9), rng.randrange(5)


def test(work):
    source = work / "expand.rv"
    source.write_text(CLIENT, encoding="utf-8")
    app = work / ("expand" + SUFFIX)
    cases = list(samples())
    data = "".join(f"{row.hex()} {width} {padding}\n" for row, width, padding in cases).encode()
    for driver in STAGES:
        for client in [ROOT / "tests/programs/formats/csv_tabs.rv", source]:
            subprocess.run([driver, "build", client, "-o", app], check=True, timeout=180)
            if client != source:
                subprocess.run([app], check=True, timeout=30)
        lines = subprocess.check_output([app], input=data, timeout=90).splitlines()
        for case, line in zip(cases, lines, strict=True):
            expected = expand(*case)
            assert bytes.fromhex(line.decode()) == expected, (case, line, expected)
        print(driver.name, len(cases), "tab layouts, binary widths and expansion limits passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp).resolve())
