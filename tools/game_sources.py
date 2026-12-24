# SPDX-License-Identifier: GPL-3.0-only
"""Keep the source-archive pins in step with the two standard library gitlinks."""
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
LANTERN = ROOT / "stdlib/lantern"
LANTERN_LOCK = ROOT / "stdlib/lantern.lock"
SDL = ROOT / "stdlib/rustv-sdl"
COMMIT = re.compile(r"[0-9a-f]{40}")


def gitlink(module):
    """Read the staged pin, including during a detached release checkout."""
    name = module.relative_to(ROOT).as_posix()
    data = subprocess.check_output(
        ["git", "-C", ROOT, "ls-files", "--stage", "--", name], text=True
    )
    match = re.fullmatch(r"160000 ([a-f0-9]{40}) 0\t" + re.escape(name) + r"\n", data)
    if not match:
        raise ValueError(f"expected a single submodule at {name}")
    return match[1]


def check_pin(module, revision):
    if not COMMIT.fullmatch(revision):
        raise ValueError(f"invalid revision for {module.name}")
    # Source archives have no index. Their lock files still identify the
    # exact source objects that an offline build must supply.
    if (ROOT / ".git").exists() and gitlink(module) != revision:
        raise ValueError(f"{module.name} submodule and lock disagree. Refresh the staged pins with tools/game_sources.py.")


def lantern_revision():
    return LANTERN_LOCK.read_text().strip()


def update():
    """Refresh from already staged gitlinks. Never move either repository."""
    import rustv_sdl
    import vendor_sdk

    engine = gitlink(LANTERN)
    revision = gitlink(SDL)
    for folder, pin in ((LANTERN, engine), (SDL, revision)):
        if not (folder / ".git").exists():
            raise ValueError(f"initialize {folder.name} with git submodule update --init")
        subprocess.run(["git", "-C", folder, "cat-file", "-e", pin + "^{commit}"], check=True)
    # Inspect the exact recorded object, even when a developer is editing
    # the engine checkout. Fail before replacing either source lock.
    with tempfile.TemporaryDirectory() as tmp:
        lock = Path(tmp) / "Cargo.lock"
        lock.write_bytes(subprocess.check_output(["git", "-C", LANTERN, "show", f"{engine}:Cargo.lock"]))
        vendor_sdk.require_graphics_pins(lock)
    rustv_sdl.refresh(SDL, revision)
    LANTERN_LOCK.write_text(engine + "\n")
    print(f"LanternEngine {engine}\nRustV-SDL {revision}")


if __name__ == "__main__":
    update()
