# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the full SDK's compressed JSON visitors through a native host."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def probe(sdk, work):
    hosts = (sdk / "packages/host-libraries.txt").read_text().splitlines()
    entries = dict(line.split() for line in hosts)
    app = work / ("snapshots.exe" if os.name == "nt" else "snapshots")
    command = ["rustc", "--edition=2021", ROOT / "tests/programs/formats/json_snapshots.rs",
               "-o", app, "-L", f"dependency={sdk}", "-L", f"dependency={sdk / 'stdlib-deps'}"]
    for name in ("rustv_modules", "rustv_std"):
        command.extend(["--extern", f"{name}={sdk / f'lib{name}.rlib'}"])
    for name in ("serde", "serde_json"):
        command.extend(["--extern", f"{name}={sdk / 'stdlib-deps' / entries[name]}"])
    subprocess.run(command, check=True, timeout=180)
    subprocess.run([app], cwd=work, check=True, timeout=180)


for folder in sys.argv[1:] or [ROOT / "build"]:
    with tempfile.TemporaryDirectory() as directory:
        probe(Path(folder).resolve(), Path(directory))
    print("Checked split JSON tokens, ignored fields, raw values, snapshot limits and streamed writes")
