# SPDX-License-Identifier: GPL-3.0-only
"""Check the embedded RustV parser against the host standard library."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from module_examples import STAGES, SUFFIX


SOURCE = """
use std url as address;

fn lookup(text raw, fn(text) -> option<address.Ip> parse) -> option<address.Ip> {
    return parse(raw);
}

fn block(text raw) -> option<address.Network> {
    return address.network(raw);
}

fn includes(text network, text host) -> option<bool> {
    let net = address.network(network)?;
    let single = address.network(host)?;
    let contains = address.contains_ip;
    return some(contains(net,single.address) && address.contains_network(net,single));
}

fn component(text raw) -> text {
    let encode = address.segment;
    encode(raw)
}

fn decode(text raw) -> result<text> {
    let read = address.decode_segment;
    read(raw)
}

fn canonical(text raw) -> option<text> {
    let ip = lookup(raw, address.ip)?;
    return some(ip.text);
}

fn version(text raw) -> option<int> {
    let ip = address.ip(raw)?;
    return some(ip.version);
}

fn octets(text raw) -> option<bytes> {
    let ip = address.ip(raw)?;
    return some(ip.octets);
}
"""

HOST = r"""
fn verify(raw: &str) {
    let expected = raw.parse::<std::net::IpAddr>().ok();
    let bytes: Option<Vec<u8>> = expected.map(|ip| match ip {
        std::net::IpAddr::V4(v) => v.octets().to_vec(),
        std::net::IpAddr::V6(v) => v.octets().to_vec(),
    });
    assert_eq!(rustv::rv_canonical(raw.into()), expected.map(|v| v.to_string()), "{raw:?}");
    assert_eq!(rustv::rv_version(raw.into()), expected.map(|v| if v.is_ipv4() { 4 } else { 6 }), "{raw:?}");
    assert_eq!(rustv::rv_octets(raw.into()).as_deref(), bytes.as_deref(), "{raw:?}");
}

fn verify_networks() {
    // Calculate both bounds independently as native unsigned integers.
    for (version, bits, raw) in [(4,32,0xc00002adu128), (6,128,0x20010db84ecd56780123456789abcdef)] {
        let name = |word| if version==4 {
            std::net::Ipv4Addr::from(word as u32).to_string()
        } else {
            std::net::Ipv6Addr::from(word).to_string()
        };
        for prefix in 0..=bits {
            let cidr = format!("{}/{prefix}", name(raw));
            let net = rustv::rv_block(cidr.clone()).unwrap();
            let mask = 1u128.checked_shl(bits-prefix).unwrap_or(0).wrapping_sub(1);
            assert_eq!(net.p_text, cidr);
            assert_eq!(net.p_prefix, u64::from(prefix));
            assert_eq!(net.p_first.p_text, name(raw & !mask));
            assert_eq!(net.p_last.p_text, name(raw | mask));
            for item in [raw, raw & !mask, raw | mask, (raw & !mask).wrapping_sub(1),
                         (raw | mask).wrapping_add(1)] {
                let single = format!("{}/{bits}", name(item));
                let fits = (item & !mask) == (raw & !mask) || prefix==0;
                assert_eq!(rustv::rv_includes(cidr.clone(),single.clone()), Some(fits), "{cidr} {single}");
            }
        }
    }
}

fn main() {
    verify_networks();
    for code in (0..=0x10ffff).step_by(251).chain(0..=255) {
        let Some(ch) = char::from_u32(code) else { continue };
        let raw = ch.to_string();
        let expected = if ch.is_ascii_alphanumeric() || "-._~".contains(ch) {
            raw.clone()
        } else {
            raw.bytes().map(|b| format!("%{b:02X}")).collect::<String>()
        };
        assert_eq!(rustv::rv_component(raw.clone()), expected);
        assert_eq!(rustv::rv_decode(expected), Ok(raw));
    }
    assert_eq!(rustv::rv_decode("a+%20%2f".into()), Ok("a+ /".into()));
    assert_eq!(rustv::rv_decode("%ff%".into()).unwrap_err(), "invalid percent-encoding");
    assert_eq!(rustv::rv_decode("%ed%a0%80".into()).unwrap_err(), "URI component is not valid UTF-8");
    for first in 0..=255 {
        verify(&format!("{first}.0.2.17"));
        verify(&format!("{first:02X}00:0:0:0:0:0:0:1"));
    }
    // Every placement of zero words, including ties and single zeros.
    for mask in 0..=255 {
        let words: [u16; 8] = std::array::from_fn(|i| {
            if mask & (1 << i) != 0 { 0 } else { (i as u16 + 1) * 0xabc }
        });
        let literal = std::net::Ipv6Addr::from(words).to_string();
        verify(&literal);
        verify(&words.iter().map(|v| format!("{v:04X}")).collect::<Vec<_>>().join(":"));
        verify(&format!("{literal}::"));
        verify(&format!("::ffff:0:{mask:x}"));
        verify(&format!("::ffff:192.0.2.{mask}"));
        verify(&format!("0:0:0:0:0:0:192.0.2.{mask}"));
    }
    for raw in ["", "::", "::1", "0.0.0.0", "255.255.255.255", "2001:0DB8::10:1",
                "::ffff:192.0.2.1", "192.0.2.01", " 192.0.2.1", "example.invalid",
                "192.0.2.1:80", "[2001:db8::1]", "fe80::1%dev0", "2001::db8::1", "雪",
                ":::1", ":::", "1:::2", "1:2:3:4:5:6:7:8::", "1:2:3:4:5:6:7::",
                "1:2:3:4:5:6:7:8:9", "::ffff:256.0.0.1", "1:2:3:4:5:6:7:127.0.0.1",
                "ffff:ffff:ffff:ffff:ffff:ffff:255.255.255.255", "::ffff:192.168.1.01",
                "1.2.3.4::", "+1.2.3.4", "::+fff", "::12345", "127.0.0.1\0"] {
        verify(raw);
    }
}
"""


def rejects(stage, source, output, item, expression):
    source.write_text("use std url as address;\n" + expression + "\n", encoding="utf-8")
    result = subprocess.run([stage, "emit-sync", source, "-o", output],
                            capture_output=True, text=True, timeout=30)
    assert result.returncode == 1, (stage, result)
    assert f"url.{item} is unavailable in synchronous modules" in result.stderr, result
    assert "only IP addresses, CIDR networks and URL segment conversions" in result.stderr, result
    return result.stderr


def main():
    with TemporaryDirectory(prefix="RustV numeric address ") as tmp:
        work = Path(tmp)
        source = work / "address.rv"
        output = work / "address.rs"
        previous = None
        for stage in STAGES:
            source.write_text(SOURCE, encoding="utf-8")
            subprocess.run([stage, "emit-sync", source, "-o", output], check=True, timeout=30)
            generated = output.read_text(encoding="utf-8")
            assert "pub mod url {" in generated and "pub fn rv_ip(" in generated
            assert "pub fn rv_network(" in generated and "pub type Network =" in generated
            assert "::url::Url" not in generated and "std::net::IpAddr" not in generated
            assert previous is None or generated == previous
            previous = generated
        output.write_text(previous + HOST, encoding="utf-8")
        executable = work / ("host" + SUFFIX)
        subprocess.run(["rustc", "--edition=2021", output, "-o", executable], check=True, timeout=90)
        subprocess.run([executable], check=True, timeout=30)

        for item in ["parse", "resolve", "host", "text", "scoped"]:
            body = f"fn bad() {{ address.{item}(); }}"
            assert len({rejects(s, source, output, item, body) for s in STAGES}) == 1
        for item, body in [
            ("Value", "fn bad(list<address.Value> items) {}"),
            ("Value", "type Location = address.Value;"),
            ("Value", "fn bad() { let items = list<address.Value>(); }"),
            ("parse", "fn bad() { let read = address.parse; }"),
        ]:
            assert len({rejects(s, source, output, item, body) for s in STAGES}) == 1
    print("Checked synchronous numeric addresses, segments and unsupported URL calls on all selected stages")


if __name__ == "__main__":
    main()
