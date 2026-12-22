// SPDX-License-Identifier: GPL-3.0-only
// Use wide arithmetic for expected results, including MIN / -1. A positive
// product of two unsigned inputs can exceed i128::MAX, so use u128 for it.
use rustv::{rv_bits, rv_changes, rv_divide};

fn unsigned(a: u64, b: u64) {
    let (x, y) = (i128::from(a), i128::from(b));
    let (add, sub, mul, distance) = rv_changes(a, b);
    let change = |v: i128| {
        let fit = u64::try_from(v).ok();
        (
            fit,
            v.clamp(0, u64::MAX as i128) as u64,
            v as u64,
            (v as u64, fit.is_none()),
        )
    };
    assert_eq!(add, change(x + y));
    assert_eq!(sub, change(x - y));
    assert_eq!(distance, (x - y).unsigned_abs() as u64);
    let v = u128::from(a) * u128::from(b);
    let fit = u64::try_from(v).ok();
    assert_eq!(
        mul,
        (fit, fit.unwrap_or(u64::MAX), v as u64, (v as u64, fit.is_none()))
    );
    let q = (b != 0).then(|| (x / y) as u64);
    let r = (b != 0).then(|| (x % y) as u64);
    assert_eq!(rv_divide(a, b), (q, r, q, r));
}

fn signed(a: i64, b: i64) {
    let (x, y) = (i128::from(a), i128::from(b));
    let change = |v: i128| {
        let fit = i64::try_from(v).ok();
        let sat = v.clamp(i64::MIN as i128, i64::MAX as i128) as i64;
        (fit, sat, v as i64, (v as i64, fit.is_none()))
    };
    assert_eq!(
        rv_changes(a, b),
        (
            change(x + y),
            change(x - y),
            change(x * y),
            (x - y).unsigned_abs() as u64
        )
    );
    let expected = if y == 0 || i64::try_from(x / y).is_err() {
        (None, None, None, None)
    } else {
        let r = (x % y + y.abs()) % y.abs();
        (
            Some((x / y) as i64),
            Some((x % y) as i64),
            Some(((x - r) / y) as i64),
            Some(r as i64),
        )
    };
    assert_eq!(rv_divide(a, b), expected);
}

fn bits(a: u64, count: u64) {
    let double = (u128::from(a) << 64) | u128::from(a);
    let left = (double >> (64 - count % 64)) as u64;
    let right = (double >> (count % 64)) as u64;
    let digits = format!("{a:064b}");
    let ones = digits.matches('1').count() as u64;
    let leading = digits.find('1').unwrap_or(64) as u64;
    let reversed = digits.chars().rev().collect::<String>();
    let trailing = reversed.find('1').unwrap_or(64) as u64;
    let reverse = u64::from_str_radix(&reversed, 2).unwrap();
    let swap = u64::from_le_bytes(a.to_be_bytes());
    let shl = (count < 64).then(|| a << count);
    let shr = (count < 64).then(|| a >> count);
    let signed_shr = (count < 64).then(|| ((a as i64 as i128) >> count) as i64);
    assert_eq!(
        rv_bits(a, count),
        (
            shl,
            shr,
            left,
            right,
            reverse,
            swap,
            ones,
            64 - ones,
            leading,
            trailing
        )
    );
    assert_eq!(
        rv_bits(a as i64, count),
        (
            shl.map(|v| v as i64),
            signed_shr,
            left as i64,
            right as i64,
            reverse as i64,
            swap as i64,
            ones,
            64 - ones,
            leading,
            trailing
        )
    );
}

fn measure(x: u64, y: u64) {
    let (a, b) = (u128::from(x), u128::from(y));
    let high = ((a * b) >> 64) as u64;
    let root = (a * a).checked_add(b * b).map(|v| v.isqrt() as u64);
    for d in [0, 1, high, high + 1, x, y, u64::MAX] {
        let scaled = (a * b).checked_div(u128::from(d)).and_then(|v| u64::try_from(v).ok());
        assert_eq!(rustv::rv_measure(x, y, d), (x.isqrt(), root, scaled), "{x}, {y}, {d}");
    }
}

fn short_formats() {
    for word in 0..=0xffffu32 {
        let (half, half_back, bfloat, bfloat_back) = rustv::rv_short_formats(u64::from(word));
        let sign = word & 0x8000;
        let exponent = (word >> 10) & 31;
        let fraction = word & 1023;
        // Compute the exact finite value using powers of two. Infinity
        // and NaN payloads have a direct mapping into the larger format.
        let magnitude = match exponent {
            0 => (fraction as f32 * 2.0f32.powi(-24)).to_bits(),
            31 => 0x7f80_0000 | (fraction << 13),
            _ => ((1024 + fraction) as f32 * 2.0f32.powi(exponent as i32 - 25)).to_bits(),
        };
        assert_eq!(half, u64::from((sign << 16) | magnitude));
        assert_eq!(bfloat, u64::from(word << 16));
        let expected = |inf, nan| u64::from(if word & 0x7fff > inf { sign | nan } else { word });
        assert_eq!(half_back, expected(0x7c00, 0x7e00));
        assert_eq!(bfloat_back, expected(0x7f80, 0x7fc0));
    }
}

fn main() {
    short_formats();
    rustv::rv_main().unwrap();
    let sign = 1 << 63;
    let mut inputs = vec![0, 1, 2, 3, 63, 64, 65, 1 << 32, sign - 1, sign, sign + 1, !1, !0];
    let mut state = 0x7350_e2ab_1304_9dedu64;
    for _ in 0..51 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        inputs.push(state);
    }
    for &a in &inputs {
        for &b in &inputs {
            signed(a as i64, b as i64);
            unsigned(a, b);
            measure(a, b);
            bits(a, b);
        }
    }
}
