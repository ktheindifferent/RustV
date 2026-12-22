# SPDX-License-Identifier: GPL-3.0-only
"""Verify BSON ObjectId text, error and timestamp compatibility."""
from pathlib import Path
import random
import subprocess
import tempfile

from module_examples import STAGES, SUFFIX

CLIENT = r'''
use std ids;
use std encoding;
use std io;

fn main() -> result<unit> {
    for invalid in [b"", b"12345678901", b"1234567890123"] {
        let err(message) = ids.object_from_bytes(invalid) else { return err("bad byte length"); };
        if message != "expected a 12-byte ObjectId" { return err(message); }
    }
    loop {
        let some(word) = io.read_line()? else { break; };
        match ids.parse_object(word) {
            ok(value) {
                let data = ids.object_bytes(value);
                if ids.object_from_bytes(data)? != value { return err("byte round trip"); }
                print(ids.object_text(value) + " " + encoding.hex(data) + " " + int_text(ids.object_ms(value)));
            }
            err(message) { print("error " + message); }
        }
    }
    ok(())
}
'''

randoms = random.Random(817)
samples = [0, 2**96 - 1]
for bit in range(96):
    samples.extend([2**bit - 1, 2**bit, 2**bit + 1])
samples.extend(randoms.getrandbits(96) for _ in range(4096))
words, expected = [], []
for i, value in enumerate(samples):
    name = f"{value:024x}"
    words.append(name.upper() if i % 2 else name)
    expected.append(f"{name} {name} {(value >> 64) * 1000}")
prefix = "error BSON error. Kind: An ObjectId-related error occurred: "
for length in range(50):
    if length == 24:
        continue
    words.append("a" * length)
    expected.append(prefix + f"invalid hex string length {length if length % 2 else length // 2}.")
for bad in ("å", "x", "?", " ", ":", "g", "G", "🤔", "雪a", "@!"):
    char = chr(bad.encode()[0])
    for offset in range(24):
        words.append("0"*offset + bad + "F"*(24 - offset - len(bad.encode()) % 2))
        expected.append(prefix + f"invalid character '{char}' encountered at index {offset}.")
for bad in ("雪", "g", "0å"):
    words.append(bad)
    expected.append(prefix + f"invalid hex string length {len(bad.encode())}.")
with tempfile.TemporaryDirectory() as folder:
    source = Path(folder) / "object_id.rv"
    program = Path(folder) / ("test" + SUFFIX)
    source.write_text(CLIENT, encoding="utf-8")
    for stage in STAGES:
        subprocess.run([stage, "build", source, "-o", program], check=True, timeout=120)
        lines = subprocess.check_output([program], input="\n".join(words)+"\n",
                                        encoding="utf-8", timeout=60).splitlines()
        for word, want, got in zip(words, expected, lines, strict=True):
            assert want == got, (stage, word, want, got)
        print(stage.name, len(samples), "ObjectIds and", len(words)-len(samples), "invalid spellings passed")
