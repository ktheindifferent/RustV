# SPDX-License-Identifier: GPL-3.0-only
"""Check byte order, block boundaries and the legacy SDK file stamps."""
import hashlib
import os
from pathlib import Path
import random
import struct
import subprocess
import tempfile

from module_examples import STAGES, SUFFIX

CLIENT = r'''
use std encoding;
use std fs;
use std io;

fn main() -> result<unit> {
    print(encoding.sha1_parts([]));
    print(encoding.sha256_parts([]));
    let stamp = fs.file_stamp(path("data"))?;
    print(fs.sha256_stamped(path("data"), stamp)?);
    let file = fs.digest(path("data"))?;
    let info = fs.scoped_file_info(path("."), "data")?;
    print(f"{file.size} {file.sha1} {info.stamp} {info.change_stamp}");
    for word in ["", "a", "å", "水\0α", "🐈"] {
        for modulus in [0, 1, 3, 300, 65536, 100000] {
            print(int_text(encoding.sha1_bucket(word, modulus)));
        }
    }
    loop {
        let some(first) = io.read_line()? else { break; };
        let some(second) = io.read_line()? else { return err("missing second part"); };
        let a = encoding.unhex(first)?;
        let b = encoding.unhex(second)?;
        let input = encoding.unhex(first + second)?;
        let parts = [b"", a, b"", b, b""];
        let full = encoding.sha1(input);
        let sha256 = encoding.sha256(input);
        if encoding.sha1_parts(parts) != full { return err("SHA-1 parts"); }
        if encoding.sha256_parts(parts) != sha256 { return err("SHA-256 parts"); }
        print(full + " " + sha256);
    }
    ok(())
}
'''


def file_stamp(path):
    meta = path.stat()
    data = struct.pack("<Q", meta.st_size) + meta.st_mtime_ns.to_bytes(16, "little")
    if os.name == "posix":
        seconds, nanos = divmod(meta.st_ctime_ns, 10**9)
        data += struct.pack("<QQqq", meta.st_dev, meta.st_ino, seconds, nanos)
    else:
        data += path.read_bytes()
    digest = hashlib.sha1(data).digest()
    return f"{digest.hex()} {int.from_bytes(digest[:8], 'little')}"


def test(folder):
    rand = random.Random(160)
    source = folder / "digests.rv"
    program = folder / ("test" + SUFFIX)
    source.write_text(CLIENT, encoding="utf-8")
    sample = rand.randbytes(131072 + 57)
    data = folder / "data"
    data.write_bytes(sample)
    expected = [hashlib.sha1(b"").hexdigest(), hashlib.sha256(b"").hexdigest(),
                hashlib.sha256(sample).hexdigest(),
                f"{len(sample)} {hashlib.sha1(sample).hexdigest()} {file_stamp(data)}"]
    for word in ["", "a", "å", "水\0α", "🐈"]:
        prefix = int.from_bytes(hashlib.sha1(word.encode()).digest()[:2], "big")
        expected.extend(str(prefix % n if n else 0) for n in [0, 1, 3, 300, 65536, 100000])
    lines = []
    for size in [*range(193), 511, 512, 513, 8191, 8192, 8193, 1000000]:
        buf = b"a" * size if size == 1000000 else rand.randbytes(size)
        for cut in sorted({0, min(1, size), size // 2, size, rand.randrange(size + 1)} if size < 1000000 else {63}):
            lines.extend([buf[:cut].hex(), buf[cut:].hex()])
            expected.append(hashlib.sha1(buf).hexdigest() + " " + hashlib.sha256(buf).hexdigest())
    for stage in STAGES:
        subprocess.run([stage, "build", source, "-o", program], check=True, timeout=180)
        result = subprocess.check_output([program], cwd=folder, encoding="utf-8",
                                         input="\n".join(lines)+"\n", timeout=60)
        for i, (want, got) in enumerate(zip(expected, result.splitlines(), strict=True)):
            assert got == want, (stage, i, got, want)
        print(stage.name, len(lines)//2, "SHA-1 and SHA-256 splits, bucket values and file stamps passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work:
        test(Path(work).resolve())
