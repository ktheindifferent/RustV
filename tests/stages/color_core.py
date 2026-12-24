# SPDX-License-Identifier: GPL-3.0-only
"""Check perceptual colors and keep the underlying coordinates opaque."""
from pathlib import Path
import subprocess
import tempfile

from module_examples import ROOT, STAGES, run

with tempfile.TemporaryDirectory() as temp:
    work = Path(temp).resolve()
    for driver in STAGES:
        assert run(work, ROOT / "tests/programs/media/color_core.rv", driver) == ""
        src = work / "probe.rv"
        src.write_text("""use std color;
fn read(color.Value value) -> f64 { value.h }
""", encoding="utf-8")
        result = subprocess.run([driver, "check", "--lib", "--fast", src], capture_output=True,
                                text=True, timeout=30)
        assert result.returncode == 1 and "unknown field h" in result.stderr, result
        print(driver.name, "colors, packed channels, alpha and hidden coordinates passed")
