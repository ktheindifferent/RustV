# SPDX-License-Identifier: GPL-3.0-only
"""Check the native PCM bindings without sending sound to a device."""
from pathlib import Path
import os
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
BUILD = ROOT / "build"


def check():
    BUILD.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="audio-device-", dir=BUILD) as folder:
        library = Path(folder) / "librustv_audio_device.rlib"
        binary = Path(folder) / ("test.exe" if os.name == "nt" else "test")
        subprocess.run(["rustc", "--edition=2021", "--crate-type=lib", "--crate-name=rustv_audio_device",
                        ROOT / "stdlib/audio_device/lib.rs", "-o", library], check=True, cwd=ROOT)
        subprocess.run(["rustc", "--edition=2021", "--test", ROOT / "tests/programs/media/audio_device.rs",
                        "--extern", f"rustv_audio_device={library}", "-o", binary], check=True, cwd=ROOT)
        config = Path(folder) / "alsa.conf"
        config.write_text("pcm.rustv_test_sink { type null }\n")
        subprocess.run([binary], check=True, timeout=30, cwd=ROOT,
                       env=dict(os.environ, ALSA_CONFIG_PATH=str(config)))


if __name__ == "__main__":
    check()
