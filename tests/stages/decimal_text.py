# SPDX-License-Identifier: GPL-3.0-only
"""Compare the shared decimal algorithms with native conversions."""
from pathlib import Path
import re
import shutil
import subprocess
from tempfile import TemporaryDirectory

from module_examples import ROOT, STAGES, SUFFIX


def normalized(power):
    """Exact 128-bit significand rounded down and unbiased exponent."""
    numerator = 10 ** max(0, power)
    denominator = 10 ** max(0, -power)
    e = numerator.bit_length() - denominator.bit_length()
    if numerator << max(0, -e) < denominator << max(0, e):
        e -= 1
    scaled = numerator << max(0, 127 - e)
    return e, scaled // (denominator << max(0, e - 127))


def verify_table():
    source = (ROOT / "core/decimal.rv").read_text(encoding="utf-8")
    blocks = re.findall(r"(\d+|_) \{ _Power\((\d+), (0x\w+), (0x\w+)\) \}", source)
    assert len(blocks) == 44
    for i, (tag, exponent, high, low) in enumerate(blocks):
        q = 16 * i - 352
        e, bits = normalized(q)
        assert tag == (str(i) if i < 43 else "_")
        assert int(exponent) == e + 1200 and bits == (int(high, 16) << 64 | int(low, 16))
        for extra in range(16):
            exact_e, exact_bits = normalized(q + extra)
            product = bits * 10**extra
            shift = product.bit_length() - 128
            assert e + shift == exact_e
            assert 0 <= exact_bits - (product >> shift) <= 2

    # Check the decimal scale and the final shift for every possible
    # binary exponent, including subnormals. Only use integer arithmetic.
    for e in range(-1074, 1024):
        k = e * 78913 // (1 << 18)
        a = (1 << max(0, e)) * 10 ** max(0, -k)
        b = (1 << max(0, -e)) * 10 ** max(0, k)
        assert b <= a < 10 * b
        assert 1 <= 62 - e - normalized(17 - k)[0] <= 8


verify_table()


with TemporaryDirectory(prefix="RustV decimal ") as directory:
    work = Path(directory)
    source = work / "example.rv"
    source.write_text("""use std text as t;
use std math as m;
fn fixed64(f64 value, int places) -> option<text> { m.fixed64(value, places) }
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
    shutil.copyfile(ROOT / "tests/programs/text/decimal_text.rs", probe)
    app = work / ("decimal" + SUFFIX)
    subprocess.run(["rustc", "--edition=2021", "-C", "opt-level=1", "-C", "overflow-checks=on",
                    probe, "-o", app], check=True, timeout=120)
    subprocess.run([app], check=True, timeout=90)

    # A math-only owner must provide fixed64 to consumers. Ordinary
    # scalar programs should stay free of the decimal and Unicode code.
    owner = work / "owner.rs"
    source.write_text("use std math; fn square(int x) -> int { math.isqrt(x) }\n", encoding="utf-8")
    consumer = work / "consumer.rv"
    consumer.write_text("use std math; fn label(f64 x) -> option<text> { math.fixed64(x, 2) }\n",
                        encoding="utf-8")
    modules = set()
    for driver in STAGES:
        subprocess.run([driver, "emit-sync", source, "-o", owner], check=True, timeout=60)
        assert b"rv_fixed64" not in owner.read_bytes() and b"rv_fixed(" not in owner.read_bytes()
        subprocess.run([driver, "emit-sync", "--export-runtime", source, "-o", owner], check=True, timeout=60)
        subprocess.run([driver, "emit-sync", "--use-root-runtime", consumer, "-o", code], check=True, timeout=60)
        modules.add((owner.read_bytes(), code.read_bytes()))
    assert len(modules) == 1
    probe.write_text("""#![deny(warnings)]
include!("owner.rs");
mod child { include!("values.rs"); }
fn main() {
    assert_eq!(child::rustv::rv_label(-0.0).as_deref(), Some("-0.00"));
    assert_eq!(child::rustv::rv_label(f64::NAN), None);
}
""", encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", probe, "-o", app], check=True, timeout=120)
    subprocess.run([app], check=True, timeout=60)
