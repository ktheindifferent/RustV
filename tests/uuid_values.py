# SPDX-License-Identifier: GPL-3.0-only
"""Compare UUID layouts, arbitrary names and the 0.0.9 diagnostic contract."""
import hashlib
from pathlib import Path
import random
import subprocess
import tempfile
import uuid

from module_examples import STAGES, SUFFIX

CLIENT = r'''
use std encoding;
use std io;
use std uuid;

fn describe(uuid.Value id) -> result<unit> {
    let raw = uuid.bytes(id);
    if uuid.from_bytes(raw)? != id || uuid.parse(uuid.simple(id))? != id ||
        uuid.parse(uuid.braced(id))? != id || uuid.parse(uuid.urn(id))? != id {
        return err("UUID round trip");
    }
    let label = option_unwrap_or(uuid.version_name(id), "-");
    let mut node = "-";
    if let some(data) = uuid.node(id) { node = encoding.hex(data); }
    let mut stamp = "-";
    if let some(time) = uuid.timestamp(id) {
        let ms = option_ok_or(uuid.unix_ms(id), "missing millisecond value")?;
        stamp = f"{time.seconds}.{time.nanos}.{ms}";
    } else if uuid.unix_ms(id) != none() { return err("unexpected timestamp"); }
    let name = uuid.hyphenated(id);
    let hex = encoding.hex(raw);
    let version = uuid.version(id);
    let variant = uuid.variant(id);
    print(f"{name} {hex} {version} {label} {variant} {node} {stamp}");
    ok(())
}

fn main() -> result<unit> {
    loop {
        let some(row) = io.read_line()? else { break; };
        if row == "#" { break; }
        match uuid.namespace(row) {
            ok(id) { describe(id)?; }
            err(message) { print("error " + message); }
        }
    }
    loop {
        let some(space) = io.read_line()? else { break; };
        let some(data) = io.read_line()? else { return err("missing name"); };
        let ns = uuid.parse(space)?;
        let name = encoding.unhex(data)?;
        print(uuid.simple(uuid.v3(ns, name)) + " " + uuid.simple(uuid.v5(ns, name)));
    }
    for size in [0, 1, 5, 7, 15, 17, 32] {
        let mut padding = "";
        for i in 0..size { padding += "X"; }
        let data = encoding.bytes(padding);
        let err(message) = uuid.from_bytes(data) else { return err("unexpected UUID"); };
        if message != f"invalid length: expected 16 bytes, found {size}" { return err(message); }
        let err(a) = uuid.v1_with_node(data) else { return err("node length"); };
        let err(b) = uuid.v6_with_node(data) else { return err("node length"); };
        if a != "expected a six-byte node" || b != a { return err(a + " " + b); }
    }
    ok(())
}
'''


def describe(value):
    high, low = value.int >> 64, value.int & (2**64 - 1)
    version = high >> 12 & 15
    labels = ["Nil", "Mac", "Dce", "Md5", "Random", "Sha1", "SortMac", "SortRand", "Custom"]
    label = labels[version] if 1 <= version <= 8 or not value.int else "Max" if version == 15 else "-"
    variant = {uuid.RESERVED_NCS: "NCS", uuid.RFC_4122: "RFC4122",
               uuid.RESERVED_MICROSOFT: "Microsoft", uuid.RESERVED_FUTURE: "Future"}[value.variant]
    node = f"{low & (2**48 - 1):012x}" if version in (1, 6) else "-"
    stamp = "-"
    if version in (1, 6, 7):
        if version == 7:
            nanos = (high >> 16) * 10**6
        else:
            ticks = ((value.time_hi_version & 4095) << 48 | value.time_mid << 32 | value.time_low
                     if version == 1 else (high >> 16) << 12 | (high & 4095))
            nanos = (ticks - 122192928000000000) * 100
        if nanos >= 0:
            stamp = f"{nanos // 10**9}.{nanos % 10**9}.{nanos // 10**6}"
    return f"{value} {value.hex} {version} {label} {variant} {node} {stamp}"


def cases(rand):
    for name in ("DNS", "uRl", "Oid", "x500"):
        yield name, describe(getattr(uuid, "NAMESPACE_" + name.upper()))
    numbers = [0, 2**128-1]
    for ticks in [0, 122192928000000000-1, 122192928000000000, 122192928000000001, 2**60-1]:
        for high in [(ticks >> 12) << 16 | 0x6000 | (ticks & 4095),
                     (ticks & 0xffffffff) << 32 | (ticks >> 32 & 65535) << 16 | 0x1000 | (ticks >> 48)]:
            numbers.append(high << 64 | 0x8000010203040506)
    numbers.extend(i << 80 | 7 << 76 for i in [0, 1, 999, 1000, 2**48-1])
    for version in range(16):
        for variant in range(8):
            for _ in range(8):
                value = rand.getrandbits(128) & ~(15 << 76 | 7 << 61)
                numbers.append(value | version << 76 | variant << 61)
    for i, number in enumerate(numbers):
        value = uuid.UUID(int=number)
        yield (value.hex.upper(), str(value), value.urn, "{" + str(value).upper() + "}")[i % 4], describe(value)

    for size in [*range(32), 33, 38, 48, 995]:
        yield "A" * size, f"error invalid length: expected length 32 for simple format, found {size}"
    for left, right in [("", ""), ("urn:uuid:", ""), ("{", "}")]:
        for count in [1, 2, 3, 4, 6, 9]:
            if count == 1 and not left:
                continue
            yield left + "-".join(["a"]*count) + right, f"error invalid group count: expected 5, found {count}"
        for i, width in enumerate([8, 4, 4, 4, 12]):
            for actual in [0, 1, width - 1, width + 1, 40]:
                groups = str(uuid.NAMESPACE_DNS).split("-")
                groups[i] = "0" * actual
                found = actual + (len(left+right) if i == 4 else 0)
                yield (left + "-".join(groups) + right,
                       f"error invalid group length in group {i}: expected {width}, found {found}")
        for char in ["\0", ":", "G", "?", " ", "å", "雪", "🐈"]:
            for index in range(38):
                word = "a"*index + char + "b"*(37-index)
                yield (left + word + right, "error invalid character: expected an optional prefix of "
                       f"`urn:uuid:` followed by [0-9a-fA-F-], found `{char}` at {len(left)+index+1}")


def check(folder):
    rand = random.Random(9562)
    source = folder / "uuid_values.rv"
    program = folder / ("test" + SUFFIX)
    source.write_text(CLIENT, encoding="utf-8")
    inputs, expected = map(list, zip(*cases(rand)))
    inputs.append("#")
    sizes = [*range(260), 4095, 4096, 4097, 1000000]
    for size in sizes:
        space = uuid.UUID(int=rand.getrandbits(128))
        data = rand.randbytes(size)
        inputs.extend([space.hex, data.hex()])
        pair = [uuid.UUID(bytes=algorithm(space.bytes + data).digest()[:16], version=v).hex
                for v, algorithm in [(3, hashlib.md5), (5, hashlib.sha1)]]
        expected.append(" ".join(pair))
    for stage in STAGES:
        subprocess.run([stage, "build", source, "-o", program], check=True, timeout=120)
        output = subprocess.check_output([program], input="\n".join(inputs)+"\n",
                                         encoding="utf-8", timeout=90)
        for i, (got, want) in enumerate(zip(output.splitlines(), expected, strict=True)):
            assert got == want, (stage, i, inputs[i][:90], got, want)
        print(stage.name, len(expected) - len(sizes), "UUID spellings and", len(sizes)*2, "names passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
