# SPDX-License-Identifier: GPL-3.0-only
"""Build a standalone WebAssembly target for RustV text programs."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

from build_portable_sdk import BUILD, ROOT
from build_web_frontend import TARGET, install_target, sysroot
from docs_licenses import write_notices
from package_portable_release import HOSTS, add_notices
from sdk_component import distribute
from web_player import template


def assemble(kit, host, stage, work):
    generated = BUILD / "portable-generated" / host
    if not (generated / "binary.rs").is_file():
        raise ValueError("build the native portable SDK in this checkout first")
    root = sysroot(False)
    web = ROOT / "web"
    flags = ["--sysroot=" + str(root), "--remap-path-prefix=" + str(ROOT) + "=rustv",
             "-Cmetadata=rustv-console-web"]
    env = dict(os.environ, RUSTV_CORE_DIR=str(generated), CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags))
    output = subprocess.check_output([
        "cargo", "build", "--offline", "--locked", "--config", BUILD / "vendor.toml",
        "--manifest-path", web / "console/Cargo.toml", "--target", TARGET, "--release", "--lib",
        "--target-dir", BUILD / "console-runtime", "--message-format=json-render-diagnostics",
    ], cwd=ROOT, env=env, text=True)
    events = [e for e in map(json.loads, output.splitlines()) if e["reason"] == "compiler-artifact"]
    if any(e["target"]["name"] == "lantern_engine" for e in events):
        raise ValueError("the standalone console target must be independent of LanternEngine")
    install_target(stage, root, events)
    write_notices(work, "web/console")
    page = template((web / "worker.js").read_text(), work, compiled=True)
    (stage / "player.html").write_text(page, encoding="utf-8")
    add_notices(stage, ("web/console",))
    shutil.copy2(ROOT / "LICENSE", stage)
    shutil.copy2(ROOT / "VERSION", stage)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kit", type=Path)
    parser.add_argument("host", choices=HOSTS)
    parser.add_argument("--output", type=Path, default=BUILD / "dist")
    args = parser.parse_args()
    distribute(args.kit.resolve(), args.host, args.output.resolve(), "console", assemble)
