# SPDX-License-Identifier: GPL-3.0-only
"""Compare the RustV WAV writer with independent RIFF and PCM fixtures."""
import math
from pathlib import Path
import random
import struct
import subprocess
import tempfile

from module_examples import STAGES, SUFFIX

CLIENT = r'''
use std encoding;
use std io;
use std math;
use std wav;

fn main() -> result<unit> {
    while let some(line) = io.read_line()? {
        let fields = text_split(line, " ");
        let mut data = list<f32>();
        for i in 2..list_len(fields) { push(data, math.from_bits(parse_int(fields[i])?)); }
        match wav.encode_pcm16(channels: parse_int(fields[1])?, samples: data, rate: parse_int(fields[0])?) {
            ok(file) { print(encoding.hex(file)); }
            err(message) { print(message); }
        }
    }
    ok(())
}
'''


def sample(bits):
    value, = struct.unpack("<f", struct.pack("<I", bits))
    if math.isnan(value):
        return 0
    value = min(1, max(-1, value)) * 32768
    return min(32767, int(math.copysign(math.floor(abs(value) + 0.5), value)))


def wave(rate, channels, values):
    if channels >= 1 << 16:
        return "invalid channel count"
    if rate >= 1 << 32:
        return "invalid sample rate"
    if not rate or not 1 <= channels < 32768 or rate * channels >= 1 << 31 or len(values) % channels:
        return "invalid PCM dimensions"
    fmt = struct.pack("<HHIIHH", 1 if channels <= 2 else 65534, channels, rate,
                      2 * channels * rate, 2 * channels, 16)
    if channels > 2:
        fmt += struct.pack("<HHI", 22, 16, (1 << min(channels, 18)) - 1)
        fmt += bytes.fromhex("0100000000001000800000aa00389b71")
    pcm = struct.pack(f"<{len(values)}h", *map(sample, values))
    payload = b"WAVEfmt " + struct.pack("<I", len(fmt)) + fmt + b"data" + struct.pack("<I", len(pcm)) + pcm
    return (b"RIFF" + struct.pack("<I", len(payload)) + payload).hex()


def cases():
    yield 44100, 1, [0, 1, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00000, 0x3f800000, 0xbf800000]
    for rate, channels in [(0, 1), (1, 0), (1, 32767), (1, 32768), (1, 65535), (0, 65536),
                           (1 << 32, 1), (1 << 31, 1), ((1 << 31) - 1, 1), (1 << 32, 1 << 16)]:
        yield rate, channels, []
    yield 8000, 2, [0]
    for edge in [-32768, -32767, -2, -1, 0, 1, 2, 32766, 32767]:
        yield 1, 1, [struct.unpack("<I", struct.pack("<f", (edge + offset) / 32768))[0]
                     for offset in (-0.501, -0.5, -0.499, 0, 0.499, 0.5, 0.501)]
    rng = random.Random(16)
    for channels in [1, 2, 3, 4, 6, 8, 16, 18, 19, 32]:
        for frames in range(25):
            yield rng.choice([8000, 22050, 44100, 48000, 192000]), channels, [
                rng.getrandbits(32) for _ in range(channels * frames)]


def test(work):
    program = work / "encode.rv"
    program.write_text(CLIENT, encoding="utf-8")
    app = work / ("encode" + SUFFIX)
    samples = list(cases())
    data = "".join(" ".join(map(str, [rate, channels, *values])) + "\n"
                   for rate, channels, values in samples).encode()
    for driver in STAGES:
        subprocess.run([driver, "build", program, "-o", app], check=True, timeout=180)
        output = subprocess.check_output([app], input=data, timeout=60).decode().splitlines()
        for case, found in zip(samples, output, strict=True):
            expected = wave(*case)
            assert found == expected, (driver, case, found, expected)
        print(driver.name, len(samples), "WAV files and dimension checks passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp).resolve())
