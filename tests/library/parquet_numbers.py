# SPDX-License-Identifier: GPL-3.0-only
"""Check the decimal spellings used when browsing external Parquet columns."""
from pathlib import Path
import os
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PROBE = r'''
include!(concat!(env!("RUSTV_CORE_DIR"), "/parquet_number.rs"));

fn main() {
    let single = |f: f32| rv__page_number(f.to_bits() as u64, true);
    let double = |f: f64| rv__page_number(f.to_bits(), false);
    for (bits, digits) in [
        (52597632f32.to_bits(), "52597632.0"),
        (0x4d69c4e0, "245124610.0"),
        (0x4a7a5739, "4101582.3"),
        (0x39800000, "0.00024414062"),
        (1, "1.0e-45"),
    ] {
        assert_eq!(single(f32::from_bits(bits)), digits);
    }
    assert_eq!(double(f64::from_bits(0xc3f78ad215954b02)), "-2.7142387196788482e19");
    assert_eq!(double(f64::from_bits(0x446863d74381239a)), "3.5993292073656323e21");
    assert_eq!(double(f64::from_bits(1)), "5.0e-324");
    for (value, digits) in [
        (-0.0, "-0.0"), (0.0, "0.0"), (1.0, "1.0"), (1e-6, "1.0e-6"),
        (1e-5, "0.00001"), (1e9, "1000000000.0"), (1e10, "1.0e10"),
        (f64::INFINITY, "null"), (f64::NEG_INFINITY, "null"), (f64::NAN, "null"),
    ] {
        assert_eq!(double(value), digits);
        assert_eq!(single(value as f32), digits);
    }
    // Exercise every normal exponent, its adjacent representable
    // values and both signs. Include the subnormal range.
    for exponent in 0u64..2047 {
        for delta in [0, 1, 2, 3, (1 << 52) - 1] {
            for sign in [0, 1] {
                let bits = sign << 63 | exponent << 52 | delta;
                let number = double(f64::from_bits(bits));
                assert_eq!(number.parse::<f64>().unwrap().to_bits(), bits);
                if exponent < 255 {
                    let bits = (sign << 31 | exponent << 23 | (delta & 0x7fffff)) as u32;
                    let number = single(f32::from_bits(bits));
                    assert_eq!(number.parse::<f32>().unwrap().to_bits(), bits);
                }
            }
        }
    }
}
'''

with tempfile.TemporaryDirectory(dir=ROOT / "build") as temp:
    source = Path(temp) / "numbers.rs"
    source.write_text(PROBE, encoding="utf-8")
    exe = source.with_suffix(".exe" if os.name == "nt" else "")
    subprocess.run(["rustc", "--edition=2021", "-A", "warnings", "-C", "opt-level=1",
                    source, "-o", exe], check=True, env={
                        **os.environ, "RUSTV_CORE_DIR": str(ROOT / "build")})
    subprocess.run([exe], check=True)
print("Parquet page decimals and binary32 and binary64 exponent boundaries passed")
