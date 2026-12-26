# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the RustV codecs with a standalone host and the installed API."""
import base64
import subprocess
from tempfile import TemporaryDirectory
from pathlib import Path

from module_examples import ROOT, STAGES, SUFFIX, run

HOST = r"""
fn check_fields() {
    for width in 1..=8 {
        let mask = u64::MAX >> (64 - width * 8);
        for field in [0, 1, mask >> 1, mask - 1, mask, mask & 0x0102030405060708] {
            let big = rustv::rv_uint_be(field, width).unwrap();
            let little = rustv::rv_uint_le(field, width).unwrap();
            let n = width as usize;
            assert_eq!(&*big, &field.to_be_bytes()[8-n..]);
            assert_eq!(&*little, &field.to_le_bytes()[..n]);
            assert_eq!(&*rustv::rv_u64_le(field), &field.to_le_bytes());
            let data: std::sync::Arc<[u8]> = [&[0xff][..], &big, &little].concat().into();
            assert_eq!(rustv::rv_read_uint_be(data.clone(), 1, width), Some(field));
            assert_eq!(rustv::rv_read_uint_le(data.clone(), 1 + width, width), Some(field));
            for offset in [2 + width, 1 << 32, u64::MAX - 1, u64::MAX] {
                assert_eq!(rustv::rv_read_uint_le(data.clone(), offset, width), None);
                assert_eq!(rustv::rv_read_uint_be(data.clone(), offset, width), None);
            }
        }
        if mask < u64::MAX {
            for encode in [rustv::rv_uint_le, rustv::rv_uint_be] {
                assert_eq!(encode(mask + 1, width).unwrap_err(), "integer does not fit the requested width");
            }
        }
    }
    for width in [0, 9, 1 << 32, u64::MAX] {
        for encode in [rustv::rv_uint_le, rustv::rv_uint_be] {
            assert_eq!(encode(0, width).unwrap_err(), "integer width must be 1 to 8 bytes");
        }
    }
}

fn check_utf16() {
    let all: String = (0..=0x10ffff).filter_map(char::from_u32).collect();
    for little in [true, false] {
        let pair = |n: u16| if little { n.to_le_bytes() } else { n.to_be_bytes() };
        let data: std::sync::Arc<[u8]> = all.encode_utf16().flat_map(pair).collect::<Vec<_>>().into();
        let n = all.len() as u64;
        assert_eq!(rustv::rv_decode_utf16(data.clone(), little, n).as_ref(), Some(&all));
        assert_eq!(rustv::rv_decode_utf16(data, little, n-1), None);
        for unit in 0..=u16::MAX {
            let expected = char::from_u32(unit.into()).map(String::from);
            assert_eq!(rustv::rv_decode_utf16(pair(unit).into(), little, 3), expected);
        }
        for units in [[0xd800, 0xd800], [0xdfff, 0], [0xd800, 0x41], [0xdc00, 0xd800]] {
            let bytes = units.into_iter().flat_map(pair).collect::<Vec<_>>();
            assert_eq!(rustv::rv_decode_utf16(bytes.into(), little, u64::MAX), None);
        }
        assert_eq!(rustv::rv_decode_utf16([0].into(), little, 4), None);
    }
}

fn main() {
    check_fields();
    check_utf16();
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
    if codec.uint_be(width: 2, value: 0xff01)? != hex"ff01" ||
       codec.read_uint_le(offset: 1, width: 2, data: sample) != some(0xffb9) ||
       codec.decode_utf16(little: true, limit: 4, data: hex"3dd842de") != some("🙂") {
        return err("field or UTF-16 decoding");
    }
    print("codecs ok");
    ok(())
}
'''


def main():
    with TemporaryDirectory(dir=ROOT / "build") as tmp:
        work = Path(tmp)
        source = ROOT / "core/encoding/encoding.rv"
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
