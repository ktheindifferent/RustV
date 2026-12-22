# SPDX-License-Identifier: GPL-3.0-only
"""Check the actual playback blocks and exercise the audio device through ALSA null."""
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

from module_examples import ROOT, STAGES, SUFFIX
from wav_read import chunk, extensible, fmt, wave


def recordings():
    empty = wave(fmt(), chunk(b"data", b""))
    yield empty, []
    for bits in (8, 16, 24, 32):
        width = bits // 8
        words = [(i * 372133) % (1 << bits) for i in range(3 * 4097)]
        raw = b"".join(w.to_bytes(width, "little") for w in words)
        if bits == 8:
            samples = [(w - 128) * 256 for w in words]
        else:
            samples = [(w >> (bits - 16)) for w in words]
            samples = [s if s < 32768 else s - 65536 for s in samples]
        yield wave(fmt(1, 3, bits), chunk(b"data", raw)), samples
        if bits == 24:
            padded = b"".join(w.to_bytes(4, "little") for w in words)
            yield wave(fmt(65534, 3, 32, extensible(1, 24)), chunk(b"data", padded)), samples
    raw = struct.pack("<9f", -2, -1, -0.5, 0, 0.5, 1, 2, float("nan"), float("inf"))
    for spec in (fmt(3, bits=32), fmt(65534, 1, 32, extensible(3, 32))):
        yield wave(chunk(b"JUNK", b"x") + b"\0", spec, chunk(b"data", raw)), [
            -32767, -32767, -16383, 0, 16383, 32767, 32767, 0, 32767,
        ]


def reference(samples, channels, targets, hz):
    """Choose each output position independently using integer arithmetic."""
    frames = len(samples) // channels
    result = []
    for output in range((frames * hz + 7999) // 8000):
        frame, fraction = divmod(output * 8000, hz)
        last = frame + 1 == frames
        values = []
        for c in range(min(channels, targets)):
            i = frame * channels + c
            value = samples[i]
            if not last:
                delta = (samples[i + channels] - value) * fraction
                value += (abs(delta) // hz) * (-1 if delta < 0 else 1)
            values.append(value)
        if channels == 1 and targets > 1:
            values.append(values[0])
        result.extend(values + [0] * (targets - len(values)))
        if last:
            break
    return struct.pack(f"<{len(result)}h", *result)


CLIENT = r"""
use std audio;

fn main() -> result<unit> {
    audio.play_wav(path("recording.wav"))
}
"""


def test(work):
    app = work / ("samples" + SUFFIX)
    probe = ROOT / "tests/audio_output.rs"
    subprocess.run(["rustc", "--edition=2021", "-L", "build", "-L", "build/stdlib-deps",
                    "--extern", "rustv_modules=build/librustv_modules.rlib", probe, "-o", app],
                   check=True, cwd=ROOT, timeout=120)
    path = work / "recording.wav"
    for raw, samples in recordings():
        path.write_bytes(raw)
        got = subprocess.check_output([app, path], timeout=15)
        assert got == struct.pack(f"<{len(samples)}h", *samples)
    for channels, frames in [(1, 0), (1, 1), (1, 4097), (2, 4101), (3, 2733), (2049, 7), (8193, 2)]:
        samples = [((i * 51323) & 65535) - 32768 for i in range(frames * channels)]
        raw = struct.pack(f"<{len(samples)}h", *samples)
        path.write_bytes(wave(fmt(channels=channels), chunk(b"data", raw)))
        for targets, hz in [(channels, 8000), (1, 3999), (2, 44100), (4, 6000), (2, 96001)]:
            got = subprocess.check_output([app, path, str(targets), str(hz)], timeout=15)
            assert got == reference(samples, channels, targets, hz), (channels, frames, targets, hz)
    print("Checked playback samples, channel mapping and sample rate conversion")
    if sys.platform != "linux":
        return
    config = work / "alsa.conf"
    config.write_text("pcm.!default { type null }\n")
    env = dict(os.environ, ALSA_CONFIG_PATH=str(config))
    source = work / "audio.rv"
    source.write_text(CLIENT)
    for stage in STAGES:
        subprocess.run([stage, "build", source, "-o", app], check=True, timeout=180)
        for raw, _ in recordings():
            path.write_bytes(raw)
            subprocess.run([app], cwd=work, env=env, check=True, timeout=15)
        for raw, reason in [
            (wave(fmt(bits=40), chunk(b"data", b"")), "unsupported WAV sample format"),
            (wave(fmt(), chunk(b"data", bytes(8192), 8200)), "Failed to read enough bytes."),
            (wave(fmt(), chunk(b"data", b"", 0xfffffffe)), "Failed to read enough bytes."),
            (wave(fmt().replace(struct.pack("<II", 8000, 16000), bytes(8)),
                  chunk(b"data", b"")), "invalid WAV sample rate"),
        ]:
            path.write_bytes(raw)
            result = subprocess.run([app], cwd=work, env=env, capture_output=True, text=True, timeout=15)
            assert result.returncode != 0 and reason in result.stderr, result
        print(stage.name, "WAV playback, unsupported formats and short reads passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        test(Path(temp).resolve())
