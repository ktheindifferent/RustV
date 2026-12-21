# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the RustV codecs with a standalone host and the installed API."""
import base64
import subprocess
from tempfile import TemporaryDirectory
from pathlib import Path

from module_examples import ROOT, STAGES, SUFFIX, run

HOST = r"""
fn main() {
    let all: std::sync::Arc<[u8]> = (0..=255).collect::<Vec<_>>().into();
    let base64: Vec<_> = include_str!("base64.txt").lines().collect();
    let lower: String = all.iter().map(|n| format!("{n:02x}")).collect();
    for len in 0..=all.len() {
        let data: std::sync::Arc<[u8]> = all[..len].into();
        assert_eq!(rustv::rv_base64(data.clone()), base64[len]);
        assert_eq!(rustv::rv_decode64(base64[len].to_owned()).unwrap(), data);
        let spelling = &lower[..len * 2];
        assert_eq!(rustv::rv_hex(data.clone()), spelling);
        assert_eq!(rustv::rv_hex_upper(data.clone()), spelling.to_ascii_uppercase());
        assert_eq!(rustv::rv_unhex(spelling.into()).unwrap(), data);
        assert_eq!(rustv::rv_unhex(spelling.to_ascii_uppercase()).unwrap(), data);
    }
    for (source, message) in [
        ("A", "Invalid input length: 1"),
        ("AAAAB", "Invalid input length: 5"),
        ("AA", "Invalid padding"),
        ("AA=", "Invalid padding"),
        ("AA=B", "Invalid symbol 61, offset 2."),
        ("AAAA=AAA", "Invalid symbol 61, offset 4."),
        ("a?==!", "Invalid symbol 33, offset 4."),
        ("AQ==\n", "Invalid symbol 10, offset 4."),
        ("_w==", "Invalid symbol 95, offset 0."),
        ("雪", "Invalid symbol 233, offset 0."),
        ("AB==", "Invalid last symbol 66, offset 1."),
        ("AAB=", "Invalid last symbol 66, offset 2."),
    ] {
        assert_eq!(rustv::rv_decode64(source.into()).unwrap_err(), message);
    }
    for x in 0..=u16::MAX {
        let x = u64::from(x);
        for n in [x, x << 48, u64::MAX - x] {
            assert_eq!(rustv::rv_hex_int(n), format!("{n:x}"));
        }
    }
    for x in 0..=127u8 {
        for y in 0..=127u8 {
            let s = String::from_utf8(vec![x, y]).unwrap();
            let expected = if x.is_ascii_hexdigit() && y.is_ascii_hexdigit() {
                Ok(std::sync::Arc::from([u8::from_str_radix(&s, 16).unwrap()]))
            } else {
                Err("invalid hex digit".to_owned())
            };
            assert_eq!(rustv::rv_unhex(s), expected);
        }
    }
    for s in ["f", "XYZ", "雪", "éa"] {
        assert_eq!(rustv::rv_unhex(s.into()).unwrap_err(), "hex value had odd length");
    }
    for s in ["é", "😸", "0x", " 0", "ff\n "] {
        assert_eq!(rustv::rv_unhex(s.into()).unwrap_err(), "invalid hex digit");
    }
}
"""

CLIENT = r'''
use std encoding as codec;
fn main() -> result<unit> {
    let sample = codec.unhex(value: "0aB9FF")?;
    if sample != hex"0ab9ff" || codec.hex(bytes: sample) != "0ab9ff" ||
       codec.hex_upper(bytes: sample) != "0AB9FF" || codec.hex_int(value: ~0) != "ffffffffffffffff" {
        return err("hexadecimal conversion");
    }
    if codec.base64(bytes: sample) != "Crn/" || codec.decode64(text: "Crn/")? != sample ||
       codec.decode64("AA==")? != hex"00" || is_ok(codec.decode64("AA=A")) {
        return err("base64 conversion");
    }
    print("codecs ok");
    ok(())
}
'''


def main():
    with TemporaryDirectory(dir=ROOT / "build") as tmp:
        work = Path(tmp)
        source = ROOT / "core/encoding.rv"
        output = work / "codecs.rs"
        for mode in ("emit-module", "emit-sync"):
            previous = None
            for driver in STAGES:
                subprocess.run([driver, mode, source, "-o", output], check=True, timeout=30)
                generated = output.read_text(encoding="utf8")
                assert previous is None or generated == previous
                previous = generated
        (work / "base64.txt").write_text("".join(
            base64.b64encode(bytes(range(size))).decode("ascii") + "\n"
            for size in range(257)), encoding="ascii")
        output.write_text(generated + HOST, encoding="utf8")
        exe = work / ("verify" + SUFFIX)
        subprocess.run(["rustc", "--edition=2021", output, "-o", exe], check=True, timeout=90)
        subprocess.run([exe], check=True, timeout=30)
        client = work / "client.rv"
        client.write_text(CLIENT, encoding="utf8")
        assert run(work, client, STAGES[-1]) == "codecs ok\n"
    print("Verified standalone RustV codecs, malformed inputs and native named calls")


if __name__ == "__main__":
    main()
