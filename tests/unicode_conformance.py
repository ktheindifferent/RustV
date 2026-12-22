# SPDX-License-Identifier: GPL-3.0-only
"""Run a local Unicode Character Database test suite through RustV's public APIs."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import zipfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from unicode_tables import SHA256, VERSION


def breaks(archive, kind):
    data = archive.read(f"auxiliary/{kind}BreakTest.txt").decode("utf-8")
    samples = []
    for number, line in enumerate(data.splitlines(), 1):
        tokens = line.partition("#")[0].split()
        if not tokens:
            continue
        assert tokens[0] == tokens[-1] == "÷" and len(tokens) % 2 == 1
        parts = []
        for mark, code in zip(tokens[::2], tokens[1::2]):
            if mark == "÷":
                parts.append("")
            parts[-1] += chr(int(code, 16))
        samples.append({"line": number, "parts": parts})
    return samples


PROGRAM = """use std unicode as u;
use std text;
use std json;

json struct Sample(int line, list<text> parts);
json struct Tests(list<Sample> graphemes);

fn main() -> result<unit> {
    let tests = json.decode::<Tests>(embed_text("cases.json"))?;
    for sample in tests.graphemes {
        let value = text_join(sample.parts, "");
        if u.graphemes(value) != sample.parts || u.count(value) != list_len(sample.parts) ||
           [for part in u.iter_graphemes(value) { part }] != sample.parts {
            return err(f"GraphemeBreakTest line {sample.line}");
        }
        let mut pos = 0;
        for i, part in sample.parts {
            if u.at(value, i) != some(part) || u.slice(value, i, i + 1) != some(part) ||
               u.index(value, pos) != some(i) || u.offset(value, i) != some(pos) {
                return err(f"GraphemeBreakTest line {sample.line} at byte {pos}");
            }
            pos += text.byte_len(part);
        }
        if u.offset(value, list_len(sample.parts)) != some(pos) {
            return err(f"GraphemeBreakTest line {sample.line} at end");
        }
    }
    ok(())
}
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ucd", type=Path)
    parser.add_argument("compiler", type=Path, nargs="?", default=ROOT / "build/rustv1")
    args = parser.parse_args()
    if hashlib.sha256(args.ucd.read_bytes()).hexdigest() != SHA256:
        parser.error(f"expected Unicode {VERSION} UCD.zip")
    with zipfile.ZipFile(args.ucd) as archive:
        data = {"graphemes": breaks(archive, "Grapheme")}
    with TemporaryDirectory(dir=ROOT / "build") as tmp:
        work = Path(tmp)
        (work / "cases.json").write_text(json.dumps(data), encoding="utf-8")
        source = work / "suite.rv"
        source.write_text(PROGRAM, encoding="utf-8")
        subprocess.run([args.compiler, "run", source], check=True, timeout=180)
    print(f"Unicode {VERSION} passed {len(data['graphemes'])} grapheme cases")


if __name__ == "__main__":
    main()
