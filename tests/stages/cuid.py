# SPDX-License-Identifier: GPL-3.0-only
"""Verify saved CUIDs, the public generators and fixed inputs for both formats."""
from hashlib import sha3_512
from pathlib import Path
import random
import re
import subprocess
import tempfile

from module_examples import ROOT, STAGES, SUFFIX

PUBLIC = r'''
use std io;
use std ids;

fn main() -> result<unit> {
    while let some(value) = io.read_line()? {
        let first = if ids.is_cuid1(value) { "1" } else { "-" };
        let second = if ids.is_cuid2(value) { "2" } else { "-" };
        print(first + second);
    }
    for i in 0..128 { print(ids.cuid1()? + " " + ids.cuid2()); }
    ok(())
}
'''
VECTORS = r'''
use std io;
use std encoding;

fn main() -> result<unit> {
    let machine = _machine("weather-雪", 87123);
    print(_format_cuid1(1800000000123, 0, machine, 35, 1679615));
    print(_format_cuid1(1800000000123, 1679615, machine, 0, 1296));
    let noise = hex"000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
    let key = _fingerprint(noise, 87123, ~0);
    print(key);
    print(_format_cuid2(1800000000123, "abcdefgh12345678qrstu9wx", ~0, key, 25));
    while let some(line) = io.read_line()? {
        let digest = _sha3_512(encoding.unhex(line)?);
        print(encoding.hex(digest) + " " + _prefix36(digest, 100));
    }
    ok(())
}
'''

DIGITS = "0123456789abcdefghijklmnopqrstuvwxyz"


def base36(value, width=1):
    out = ""
    while value:
        value, digit = divmod(value, 36)
        out = DIGITS[digit] + out
    return out.rjust(width, "0")


def exercise(source, *modules):
    path = work / "client.rv"
    path.write_text(source, encoding="utf-8")
    subprocess.run([driver, "build", *modules, path, "-o", exe], check=True, timeout=180)
    return subprocess.check_output([exe], input="\n".join(inputs) + "\n", encoding="utf-8",
                                   timeout=120).splitlines()


words = [prefix + "7"*size for prefix in ("", "A", "z", "c", "Å", "9") for size in range(37)]
words += ["c" + "a"*i + bad + "a"*(23-i) for bad in "A!Z- /_:雪" for i in range(24)]
words += ["c" + "b"*23 + "å", "c" + "0"*23 + "Z", "c" + "0"*23 + "!", "c1"]
rng = random.Random(3881)
blocks = [b"", b"abc"] + [rng.randbytes(size) for size in (*range(1, 150), 215, 216, 217, 4096)]
ts = 1800000000123
host = "weather-雪"
machine = base36((sum(map(ord, host)) + len(host.encode()) + 36) % 1296, 2) + base36(87123 % 1296, 2)
thread = 2**64 - 1
key = sha3_512(bytes(range(32)) + (87123).to_bytes(16, "big") + thread.to_bytes(16, "big")).digest()
fingerprint = base36(int.from_bytes(key, "big"))[:32]
material = (ts.to_bytes(16, "big") + b"abcdefgh12345678qrstu9wx" +
            thread.to_bytes(8, "big") + fingerprint.encode())
expected = ["c" + base36(ts) + "0000" + machine + "000zzzzz",
            "c" + base36(ts) + "zzzz" + machine + "00000100", fingerprint,
            "z" + base36(int.from_bytes(sha3_512(material).digest(), "big"))[:23]]
for block in blocks:
    digest = sha3_512(block).digest()
    expected.append(digest.hex() + " " + base36(int.from_bytes(digest, "big")))

with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    exe = work / ("check" + SUFFIX)
    for driver in STAGES:
        inputs = words
        actual = exercise(PUBLIC)
        for word, line in zip(words, actual[:len(words)], strict=True):
            v1 = word.isascii() and len(word) in (25, 26) and word.startswith("c")
            v2 = re.fullmatch("[a-z][a-z0-9]{1,31}", word)
            assert line == ("1" if v1 else "-") + ("2" if v2 else "-"), (word, line)
        ids = actual[len(words):]
        assert len(ids) == 128 and len({pair.split()[1] for pair in ids}) == len(ids)
        for i, pair in enumerate(ids):
            old, new = pair.split()
            assert re.fullmatch("c[a-z0-9]{24,25}", old) and old[-16:-12] == base36(i, 4), old
            assert old[-12:-8] == ids[0].split()[0][-12:-8]
            assert re.fullmatch("[a-z][a-z0-9]{23}", new), new
        inputs = [block.hex() for block in blocks]
        results = exercise(VECTORS, ROOT / "core/ids/cuid.rv", ROOT / "core/hash/sha3.rv")
        for index, (want, got) in enumerate(zip(expected, results, strict=True)):
            assert want == got, (driver, index, want, got)
        print(driver.name, len(words), "saved spellings, 128 pairs and", len(blocks), "SHA3 inputs passed")
