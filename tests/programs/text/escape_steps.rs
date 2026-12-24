// SPDX-License-Identifier: GPL-3.0-only
//! Feed the RustV decoder and the independent seed the same iterator.
//! The next source scalar must agree even after an invalid escape.
#[allow(dead_code)]
#[path = "../../../bootstrap/literals.rs"]
mod seed;
type Result<T> = std::result::Result<T, String>;
include!(env!("RUSTV_ESCAPES"));

fn decoded(input: &mut std::str::Chars<'_>) -> Result<char> {
    use rustv::{rv_Escape, rv_escape_step};
    let mut state = rv_Escape::v_Start;
    loop {
        let ch = input.next().map_or(0x110000, u64::from);
        state = rv_escape_step(state, ch)?;
        if let rv_Escape::v_Value(code) = state {
            return Ok(char::from_u32(u32::try_from(code).unwrap()).unwrap());
        }
    }
}

fn check(source: &str) {
    let mut first = source.chars();
    let mut second = source.chars();
    let expected = seed::escape(&mut first);
    let actual = decoded(&mut second);
    assert_eq!(
        (actual, second.as_str()),
        (expected, first.as_str()),
        "{source:?}"
    );
}

fn main() {
    for scalar in 0..=0x110000 {
        check(&format!("u{{{scalar:x}}}x"));
    }
    for high in 0..=127u8 {
        for low in 0..=127u8 {
            let (a, b) = (char::from(high), char::from(low));
            check(&format!("x{a}{b}x"));
            check(&format!("u{{1_{a}{b}}}x"));
        }
    }
    for source in [
        "", "x", "x0", "u", "u{", "u{1_2", "u{1_", "u{_}", "u{1雪}", "x0🦀Z",
    ] {
        check(source);
    }
}
