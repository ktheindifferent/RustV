# SPDX-License-Identifier: GPL-3.0-only
"""Compare the public ULID API to independent arbitrary-precision integers."""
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
    loop {
        let some(word) = io.read_line()? else { break; };
        match ids.parse_ulid(word) {
            ok(value) {
                let data = ids.ulid_bytes(value);
                if ids.ulid_from_bytes(data)? != value { return err("byte round trip"); }
                print(ids.ulid_text(value) + " " + encoding.hex(data) + " " + int_text(ids.ulid_ms(value)));
            }
            err(message) { print("error " + message); }
        }
    }
    ok(())
}
'''
ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"
randoms = random.Random(4039)
samples = [0, 2**128 - 1]
for bit in range(128):
    samples.extend([2**bit - 1, 2**bit, 2**bit + 1])
samples.extend(randoms.getrandbits(128) for _ in range(4096))
words, expected = [], []
for index, value in enumerate(samples):
    name = "".join(ALPHABET[(value >> shift) & 31] for shift in range(125, -1, -5))
    words.append(name.lower() if index % 2 else name)
    expected.append(f"{name} {value:032x} {value >> 80}")
for word in ("", "8" + "0"*25, "Z", "０", "x" + "1"*25):
    words.append(word)
    expected.append("error ULID must start with a digit from 0 to 7")
for word in ("0", "0"*25, "7"*27, "1"*25 + "雪"):
    words.append(word)
    expected.append("error invalid length")
for invalid in "IiLlOoUu#- /,.":
    for position in range(1, 26):
        words.append("0"*position + invalid + "Z"*(25-position))
        expected.append("error invalid character")
words.append("0"*23 + "雪")
expected.append("error invalid character")
with tempfile.TemporaryDirectory() as folder:
    source = Path(folder) / "ulid.rv"
    program = Path(folder) / ("test" + SUFFIX)
    source.write_text(CLIENT, encoding="utf-8")
    for stage in STAGES:
        subprocess.run([stage, "build", source, "-o", program], check=True, timeout=120)
        lines = subprocess.check_output([program], input="\n".join(words)+"\n",
                                        encoding="utf-8", timeout=60).splitlines()
        for word, want, got in zip(words, expected, lines, strict=True):
            assert want == got, (stage, word, want, got)
        print(stage.name, len(samples), "ULIDs and", len(words)-len(samples), "invalid spellings passed")
