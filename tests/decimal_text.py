# SPDX-License-Identifier: GPL-3.0-only
"""Compare the shared decimal algorithms with native conversions."""
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from module_examples import ROOT, STAGES, SUFFIX


with TemporaryDirectory(prefix="RustV decimal ") as directory:
    work = Path(directory)
    source = work / "example.rv"
    source.write_text("""use std text as t;
fn single(text field) -> option<f32> { t.parse_f32(field) }
fn double(text field) -> option<f64> { t.parse_f64(field) }
fn decimal32(f32 value) -> text { t.decimal32(value) }
fn decimal(f64 value) -> text { t.decimal(value) }
fn fixed(f64 value, int places) -> result<text> { t.fixed(value, places) }
fn scientific(f64 value, int places) -> result<text> { t.scientific(value, places) }
""", encoding="utf-8")
    code = work / "values.rs"
    outputs = set()
    for driver in STAGES:
        subprocess.run([driver, "emit-sync", "--inline", source, "-o", code], check=True, timeout=60)
        outputs.add(code.read_bytes())
    assert len(outputs) == 1
    probe = work / "decimal.rs"
    shutil.copyfile(ROOT / "tests/decimal_text.rs", probe)
    app = work / ("decimal" + SUFFIX)
    subprocess.run(["rustc", "--edition=2021", "-C", "opt-level=1", "-C", "overflow-checks=on",
                    probe, "-o", app], check=True, timeout=120)
    subprocess.run([app], check=True, timeout=90)
