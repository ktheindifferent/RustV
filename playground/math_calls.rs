// SPDX-License-Identifier: GPL-3.0-only
//! Keep all 64 bits on calls between WebAssembly and the interpreter.
//! A scalar math operation completes in one poll.
use super::ready;
use crate::math;
use std::cell::Cell;

macro_rules! scalar {
    ($($export:ident($($arg:ident: $ty:ty),*) -> $out:ty = $body:ident;)*) => {$(
        #[no_mangle]
        pub extern "C" fn $export($($arg: $ty),*) -> $out {
            ready(async { Ok(math::$body($($arg),*).await) }).expect("synchronous math")
        }
    )*};
}

scalar! {
    math_magnitude(value: i64) -> u64 = rv_magnitude;
    math_swap_bytes16(bits: u64) -> u64 = rv_swap_bytes16;
    math_swap_bytes32(bits: u64) -> u64 = rv_swap_bytes32;
    math_mul_high(x: u64, y: u64) -> u64 = rv_mul_high;
    math_isqrt(value: u64) -> u64 = rv_isqrt;
    math_abs(x: f32) -> f32 = rv_abs;
    math_abs64(x: f64) -> f64 = rv_abs64;
    math_finite(x: f32) -> bool = rv_finite;
    math_finite64(x: f64) -> bool = rv_finite64;
    math_is_nan(x: f32) -> bool = rv_is_nan;
    math_is_nan64(x: f64) -> bool = rv_is_nan64;
    math_is_infinite(x: f32) -> bool = rv_is_infinite;
    math_is_infinite64(x: f64) -> bool = rv_is_infinite64;
    math_min(a: f32, b: f32) -> f32 = rv_min;
    math_min64(a: f64, b: f64) -> f64 = rv_min64;
    math_max(a: f32, b: f32) -> f32 = rv_max;
    math_max64(a: f64, b: f64) -> f64 = rv_max64;
    math_floor(x: f32) -> f32 = rv_floor;
    math_floor64(x: f64) -> f64 = rv_floor64;
    math_ceil(x: f32) -> f32 = rv_ceil;
    math_ceil64(x: f64) -> f64 = rv_ceil64;
    math_round(x: f32) -> f32 = rv_round;
    math_round64(x: f64) -> f64 = rv_round64;
    math_signum(x: f32) -> f32 = rv_signum;
    math_total_less(x: f32, y: f32) -> bool = rv_total_less;
    math_total_less64(x: f64, y: f64) -> bool = rv_total_less64;
    math_half_bits(value: f32) -> u64 = rv_half_bits;
    math_from_half_bits(bits: u64) -> f32 = rv_from_half_bits;
    math_bfloat_bits(value: f32) -> u64 = rv_bfloat_bits;
    math_from_bfloat_bits(bits: u64) -> f32 = rv_from_bfloat_bits;
    math_pi() -> f32 = rv_pi;
    math_pi64() -> f64 = rv_pi64;
    math_radians(degrees: f32) -> f32 = rv_radians;
    math_radians64(degrees: f64) -> f64 = rv_radians64;
    math_degrees(radians: f32) -> f32 = rv_degrees;
    math_degrees64(radians: f64) -> f64 = rv_degrees64;
}

// Every integer bit pattern can be a valid result. Return presence
// separately and let the caller read the value immediately on success.
// The single-threaded instance belongs to one program.
thread_local! {
    static VALUE: Cell<u64> = const { Cell::new(0) };
}

#[no_mangle]
pub extern "C" fn math_value() -> u64 {
    VALUE.get()
}

macro_rules! optional {
    ($($export:ident($($arg:ident: $ty:ty),*) = $body:ident;)*) => {$(
        #[no_mangle]
        pub extern "C" fn $export($($arg: $ty),*) -> bool {
            let value = ready(async { Ok(math::$body($($arg),*).await) }).expect("synchronous math");
            if let Some(bits) = value {
                VALUE.set(bits as u64);
                true
            } else {
                false
            }
        }
    )*};
}

optional! {
    math_floor_multiple_i64(value: i64, step: i64) = rv_floor_multiple_i64;
    math_hypot_int(x: u64, y: u64) = rv_hypot_int;
    math_mul_div(value: u64, multiplier: u64, divisor: u64) = rv_mul_div;
    math_floor_int(value: f64) = rv_floor_int;
    math_truncate_u64(value: f64) = rv_truncate_u64;
    math_integer(value: f64) = rv_integer;
}
