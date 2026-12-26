# SPDX-License-Identifier: GPL-3.0-only
"""Verify streaming RIFF inspection, malformed chunks and every PCM16 value."""
from pathlib import Path
import struct
import subprocess
import tempfile

from module_examples import STAGES, SUFFIX

CLIENT = r'''
use std io;
use std math;
use std wav;

fn main() -> result<unit> {
    while let some(name) = io.read_line()? {
        let file = path(name);
        match wav.info(file) {
            ok(meta) {
                if wav.info(file)? != meta { return err("header changed"); }
                print(f"{meta.channels} {meta.rate} {meta.frames} {meta.bits}");
            }
            err(reason) { print(reason); }
        }
        match wav.read_pcm16(file) {
            ok(samples) {
                let mut bits = list<text>();
                for value in samples { push(bits, int_text(math.bits(value))); }
                print(text_join(bits, " "));
            }
            err(reason) { print(reason); }
        }
    }
    ok(())
}
'''


def chunk(tag, body, size=None):
    return tag + struct.pack("<I", len(body) if size is None else size) + body


def wave(*parts):
    return chunk(b"RIFF", b"WAVE" + b"".join(parts))


def fmt(tag=1, channels=1, bits=16, extra=b"", stride=None, speed=None, rate=8000):
    if stride is None:
        stride = channels * ((bits + 7) // 8)
    if speed is None:
        speed = stride * rate
    return chunk(b"fmt ", struct.pack("<HHIIHH", tag, channels, rate, speed, stride, bits) + extra)


def extensible(subtype, valid):
    return struct.pack("<HHII", 22, valid, 0, subtype) + bytes.fromhex("00001000800000aa00389b71")


def samples(raw):
    return " ".join(str(struct.unpack("<I", struct.pack("<f", item / 32768))[0])
                    for item, in struct.iter_unpack("<h", raw))


def cases():
    short = "Failed to read enough bytes."
    invalid = "Ill-formed WAVE file: "
    unsupported = "The wave format of the file is not supported."
    other = "expected 16-bit PCM WAV"
    data = chunk(b"data", b"\0" * 12)
    pcm = "0 0 0 0 0 0"
    for count in (0, 1, 32767, 32768, 32769, 65536):
        raw = b"".join(struct.pack("<h", n - 32768) for n in range(count))
        yield wave(fmt(), chunk(b"data", raw)), f"1 8000 {count} 16", samples(raw)
    for size in [0, 2, 24]:
        yield wave(fmt(extra=bytes(size)), data), "1 8000 6 16", pcm
    for pad in [b"", b"\0"]:
        junk = chunk(b"JUNK", b"123") + pad
        yield wave(junk, fmt(channels=2), junk, data), "2 8000 3 16", pcm
    yield wave(chunk(b"LIST", b"x" * 65536), fmt(), data), "1 8000 6 16", pcm
    yield wave(fmt(), chunk(b"fact", b"\0" * 4), data), "1 8000 6 16", pcm
    yield wave(fmt(65534, 3, 16, extensible(1, 16)), data), "3 8000 2 16", pcm
    yield wave(fmt(65534, 3, 16, extensible(1, 0)), data), "3 8000 2 16", pcm
    for tag, bits, extra in [(1, 8, b""), (1, 24, b""), (3, 32, b""), (3, 32, b"\0\0"),
                             (65534, 32, extensible(3, 32))]:
        yield wave(fmt(tag, bits=bits, extra=extra), data), f"1 8000 {96 // bits} {bits}", other
    yield wave(fmt(65534, 1, 32, extensible(1, 24)), data), "1 8000 3 24", other
    yield wave(fmt(), chunk(b"data", b"", 0xfffffffe)), "1 8000 2147483647 16", short
    valid = wave(fmt(channels=2), data)
    for i in range(len(valid)):
        yield valid[:i], short if i < 44 else "2 8000 3 16", short
    for raw, reason in [
        (b"riff", "no RIFF tag found"), (b"RIFF1234wave", "no WAVE tag found"),
        (wave(data), "missing fmt chunk"), (wave(chunk(b"fmt ", b"")), "invalid fmt chunk size"),
        (wave(fmt(channels=0)), "file contains zero channels"),
        (wave(fmt(stride=1)), "sample bits exceeds size of sample"),
        (wave(fmt(speed=1)), "inconsistent fmt chunk"),
        (wave(fmt(65534, extra=extensible(1, 17)), data), "valid bits exceed sample size"),
        (wave(fmt(65534, bits=32, extra=extensible(3, 33)), data), "valid bits exceed sample size"),
        (wave(fmt(channels=2, stride=5), data), "inconsistent fmt chunk"),
        (wave(fmt(3, 2, 32, stride=9), data), "inconsistent fmt chunk"),
        (wave(fmt(65534, 3, 16, extensible(1, 16), stride=7), data), "inconsistent fmt chunk"),
        (wave(fmt(bits=7)), "bits per sample is not a multiple of 8"),
        (wave(fmt(bits=0)), "bits per sample is 0"),
        (wave(fmt(extra=b"1234")), "unexpected fmt chunk size"),
        (wave(fmt(3, bits=16)), "bits per sample is not 32"),
        (wave(fmt(3, bits=32, extra=b"xx")), "unexpected WAVEFORMATEX size"),
        (wave(fmt(65534, extra=bytes(24))), "unexpected WAVEFORMATEXTENSIBLE size"),
        (wave(fmt(), chunk(b"data", b"x")), "data chunk length is not a multiple of sample size"),
        (wave(fmt(channels=2), chunk(b"data", b"xx")), "invalid data chunk length"),
    ]:
        yield raw, invalid + reason, invalid + reason
    for spec in [fmt(rate=0), fmt(3, bits=32, rate=0), fmt(65534, extra=extensible(1, 16), rate=0)]:
        yield wave(spec, data), "invalid WAV sample rate", "invalid WAV sample rate"
    for spec in [fmt(2), fmt(65534, extra=extensible(9, 16))]:
        yield wave(spec, data), unsupported, unsupported


def test(work):
    records = list(cases())
    source = work / "read.rv"
    source.write_text(CLIENT, encoding="utf-8")
    app = work / ("read" + SUFFIX)
    names = []
    for i, (raw, _, _) in enumerate(records):
        names.append(f"{i}.wav")
        (work / names[-1]).write_bytes(raw)
    for driver in STAGES:
        subprocess.run([driver, "build", source, "-o", app], check=True, timeout=180)
        output = subprocess.check_output([app], cwd=work, input="".join(s + "\n" for s in names).encode(),
                                         timeout=60).decode().splitlines()
        assert len(output) == 2 * len(records)
        for i, (_, header, result) in enumerate(records):
            assert output[2*i] == header, (i, output[2*i], header)
            assert output[2*i+1] == result, (i, output[2*i+1][:100], result[:100])
        print(driver.name, len(records), "WAV headers, samples, metadata chunks and errors passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp).resolve())
