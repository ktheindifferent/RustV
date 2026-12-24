"""Exercise the actual LanternEngine backend with a headless SDL video driver."""
import argparse
import array
import hashlib
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
from lantern_pixels import png_content

ROOT = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("sdk", type=Path)
sdk = parser.parse_args().sdk.resolve()
compiler = sdk / "rustv1"
version = (sdk / "lantern-engine/REVISION").read_text().strip()
for entry in (sdk / "sdk.version").read_text().splitlines():
    expected, sep, file = entry.partition("  build/")
    if sep:
        assert not (sdk / file).is_symlink(), file
        assert hashlib.sha256((sdk / file).read_bytes()).hexdigest() == expected, file
assert subprocess.check_output([compiler, "--lantern"], text=True).strip() == f"LanternEngine {version}"
pin = tomllib.loads((ROOT / "stdlib/sdl.lock").read_text())
sdl = f"RustV-SDL {pin['sdl']} {pin['revision']}"
assert subprocess.check_output([compiler, "--sdl"], text=True).strip() == sdl
assert sdl in (sdk / "sdk.version").read_text().splitlines()
sdl_root = sdk / "sources/rustv-sdl"
assert (sdl_root / "sdl.lock").read_bytes() == (ROOT / "stdlib/sdl.lock").read_bytes()
for driver in ("cargo.sh", "cross.sh"):
    assert (sdl_root / "tools" / driver).stat().st_mode & 0o111
for path in (ROOT / "stdlib/sdl").rglob("*"):
    if path.is_file():
        assert (sdl_root / "port" / path.relative_to(ROOT / "stdlib/sdl")).read_bytes() == path.read_bytes()


# Both native profile entry forms use the actual SDK binding and input
# alias protection. No Cargo workspace or generated Rust host is required.
with tempfile.TemporaryDirectory() as tmp:
    game = Path(tmp) / "src"
    game.mkdir()
    main = game / "main.rv"
    main.write_text("""use rust native;
mod panel;
use sdl3_sys::everything::{SDL_GetVersion, SDL_VERSION};
fn main() {
    assert_eq!(SDL_GetVersion(), SDL_VERSION);
    panel::draw();
}
""")
    panel = game / "panel.rv"
    panel.write_text("""use rust native;
pub fn draw() {
    let frame = lantern_engine::Frame::new(4, 3);
    assert_eq!(frame.pixels().len(), 12);
}
""")
    output = game.parent / "panel"
    subprocess.run([compiler, "build", "--lantern-host", game, "-o", output], check=True)
    subprocess.run([output], check=True)
    protected = panel.read_bytes()
    failure = subprocess.run([compiler, "build", "--lantern-host", game, "-o", panel],
                             capture_output=True)
    assert failure.returncode and b"aliases source" in failure.stderr and panel.read_bytes() == protected
    main.write_text("""use rust native;
use sdl3_sys::everything::{SDL_GetVersion, SDL_VERSION};
fn main() { assert_eq!(SDL_GetVersion(), SDL_VERSION); }
""")
    subprocess.run([compiler, "build", "--sdl-host", main, "-o", output], check=True)
    subprocess.run([output], check=True)


def postcard(data):
    _, pixels = png_content(data, 512, 288)
    assert not any(pixels[::2049])
    # Golden pixels, including the engine's gradient and edge coverage.
    assert hashlib.sha256(pixels).hexdigest() == "019ae869559d76a384f408eb5757d7116f7f60818e61f6a61504d8378faeab9e"


with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    isolated = {"PATH": "", "HOME": tmp, "CARGO_HOME": tmp, "CARGO_NET_OFFLINE": "true"}
    run_env = {**isolated, "SDL_VIDEO_DRIVER": "dummy", "SDL_AUDIO_DRIVER": "dummy"}

    def build(source):
        executable = work / source.stem
        subprocess.run([compiler, "build", source, "-o", executable], check=True, cwd=work,
                       env=isolated if (sdk / "backend").is_dir() else None, timeout=90)
        return executable

    def run(source, *args):
        return subprocess.check_output([build(source), *args], cwd=work, env=run_env, timeout=15)

    decode = build(ROOT / "tests/programs/lantern/lantern_rgba.rv")

    def snapshot(png, width, height):
        headers, _ = png_content(png, width, height)
        pixels = subprocess.check_output([decode], input=png, cwd=work, env=isolated, timeout=30)
        assert len(pixels) == width * height * 4
        return headers, pixels

    assert run(ROOT / "tests/programs/media/images.rv") == b""
    assert run(ROOT / "tests/programs/lantern/lantern.rv") == b""
    assert run(ROOT / "tests/programs/lantern/sprites.rv") == b""
    assert run(ROOT / "tests/programs/lantern/textured_mesh.rv") == b""
    assert run(ROOT / "tests/programs/lantern/tinted.rv") == b""
    assert run(ROOT / "tests/programs/lantern/paths.rv") == b""
    assert run(ROOT / "tests/programs/lantern/lantern_canvas.rv") == b""
    assert run(ROOT / "tests/programs/lantern/burst.rv") == b""
    subprocess.run([sys.executable, ROOT / "tools/lantern_fonts.py", sdk, "--check"], check=True)
    postcard(run(ROOT / "examples/lantern/postcard.rv"))
    card = run(ROOT / "examples/lantern/source_card.rv")
    expected = snapshot((ROOT / "tests/fixtures/source-card.png").read_bytes(), 704, 336)
    assert snapshot(card, 704, 336) == expected, "regenerate the source card"
    study = ROOT / "examples/lantern/color_study.rv"
    palette = snapshot((ROOT / "docs/assets/color-study.png").read_bytes(), 888, 474)
    assert snapshot(run(study), 888, 474) == palette, "regenerate the color study"
    assert snapshot(run(study, "teal", "#ff7510"), 888, 474) != palette
    assert run(ROOT / "examples/lantern/window.rv", "--smoke") == b"four frames\n"
    effects = ROOT / "tests/programs/lantern/lantern_effects.rv"
    assert run(effects, "silent") == b""
    for mode in ["tone", "noise", "sample", "pcm", "song"]:
        output = work / f"{mode}.pcm"
        disk = {**run_env, "SDL_AUDIO_DRIVER": "disk", "SDL_AUDIO_DISK_OUTPUT_FILE": str(output)}
        result = subprocess.run([work / effects.stem, mode], env=disk, cwd=work,
                                capture_output=True, timeout=10)
        assert result.returncode == 0 and not result.stdout, result
        assert b"format=F32LE channels=2 freq=44100" in result.stderr, result.stderr
        samples = array.array("f", output.read_bytes())
        left, right = samples[::2], samples[1::2]
        assert left and len(left) == len(right)
        if mode in ("sample", "pcm"):
            assert not any(left) and max(right) == 0.5 and min(right) == 0.0
            assert right.count(0.5) >= 64 and not any(right[-64:])
        elif mode == "song":
            assert not any(left) and max(right) > 0.25 and min(right) < -0.25
            assert sum(x != 0 for x in right) > 256 and not any(right[-64:])
        elif mode == "tone":
            assert left == right and 0.48 < max(left) <= 0.5
            assert sum(a <= 0 < b for a, b in zip(left, left[1:])) == 80
        else:
            assert left == right and 0.38 < max(left) <= 0.4 and min(left) < -0.38
            assert sum(x != 0 for x in left) == 4410
    print("Verified stereo samples from Lantern tone, noise, WAV, PCM and music via SDL disk audio")
    # The shared SDK path and engine must agree on Image and Vec2 identities.
    if (sdk / "backend").is_dir():
        shared = work / "shared.rv"
        shared.write_text("use std parquet;\n" + (ROOT / "examples/lantern/postcard.rv").read_text())
        postcard(run(shared))
        shared.write_text("use std parquet;\n" + (ROOT / "examples/lantern/source_card.rv").read_text())
        assert snapshot(run(shared), 704, 336) == expected
    print("LanternEngine pixel, texture, input, window and callback checks passed")

subprocess.run([sys.executable, ROOT / "tests/sdk/lantern_host.py", sdk], check=True)
