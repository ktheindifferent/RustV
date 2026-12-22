//! Scalar operations on 64-bit integers and IEEE binary32 and binary64.
use rustv_std::RvInteger;

pub async fn rv_from_int(value: u64) -> f32 { value as f32 }
pub async fn rv_real(value: u64) -> f64 { value as f64 }
pub async fn rv_real_i64(value: i64) -> f64 { value as f64 }
pub async fn rv_add_i64(a: i64, b: i64) -> Option<i64> { a.checked_add(b) }
pub async fn rv_sub_i64(a: i64, b: i64) -> Option<i64> { a.checked_sub(b) }
pub async fn rv_mul_i64(a: i64, b: i64) -> Option<i64> { a.checked_mul(b) }
pub async fn rv_div_i64(a: i64, b: i64) -> Option<i64> { a.checked_div(b) }
pub async fn rv_rem_i64(a: i64, b: i64) -> Option<i64> { a.checked_rem(b) }
pub async fn rv_div_euclid_i64(a: i64, b: i64) -> Option<i64> { a.checked_div_euclid(b) }
pub async fn rv_rem_euclid_i64(a: i64, b: i64) -> Option<i64> { a.checked_rem_euclid(b) }
pub async fn rv_widen(value: f32) -> f64 { f64::from(value) }
pub async fn rv_narrow(value: f64) -> f32 { value as f32 }
pub async fn rv_bits(value: f32) -> u64 { u64::from(value.to_bits()) }
pub async fn rv_bits64(value: f64) -> u64 { value.to_bits() }
pub async fn rv_from_bits(bits: u64) -> f32 { f32::from_bits(bits as u32) }
pub async fn rv_from_bits64(bits: u64) -> f64 { f64::from_bits(bits) }

pub async fn rv_i64_bits(value: i64) -> u64 { value as u64 }
pub async fn rv_i64_from_bits(bits: u64) -> i64 { bits as i64 }
pub async fn rv_swap_bytes64<T: RvInteger>(bits: T) -> T {
    T::rv_from_bits(bits.integer().swap_bytes() >> (64 - T::WIDTH))
}
pub async fn rv_min64(a: f64, b: f64) -> f64 { a.min(b) }
pub async fn rv_max64(a: f64, b: f64) -> f64 { a.max(b) }
pub async fn rv_clamp64(value: f64, lower: f64, upper: f64) -> f64 { value.clamp(lower, upper) }
pub async fn rv_trunc_i64(value: f64) -> i64 { value as i64 }
pub async fn rv_saturating_int64(value: f64) -> u64 { value as u64 }
pub async fn rv_checked_add<T: RvInteger>(a: T, b: T) -> Option<T> { a.checked_add(b) }
pub async fn rv_checked_sub<T: RvInteger>(a: T, b: T) -> Option<T> { a.checked_sub(b) }
pub async fn rv_checked_mul<T: RvInteger>(a: T, b: T) -> Option<T> { a.checked_mul(b) }
pub async fn rv_checked_div<T: RvInteger>(a: T, b: T) -> Option<T> { a.checked_div(b) }
pub async fn rv_checked_rem<T: RvInteger>(a: T, b: T) -> Option<T> { a.checked_rem(b) }
pub async fn rv_checked_div_euclid<T: RvInteger>(a: T, b: T) -> Option<T> { a.checked_div_euclid(b) }
pub async fn rv_checked_rem_euclid<T: RvInteger>(a: T, b: T) -> Option<T> { a.checked_rem_euclid(b) }
pub async fn rv_saturating_add<T: RvInteger>(a: T, b: T) -> T { a.saturating_add(b) }
pub async fn rv_saturating_sub<T: RvInteger>(a: T, b: T) -> T { a.saturating_sub(b) }
pub async fn rv_saturating_mul<T: RvInteger>(a: T, b: T) -> T { a.saturating_mul(b) }
pub async fn rv_wrapping_add<T: RvInteger>(a: T, b: T) -> T { a.wrapping_add(b) }
pub async fn rv_wrapping_sub<T: RvInteger>(a: T, b: T) -> T { a.wrapping_sub(b) }
pub async fn rv_wrapping_mul<T: RvInteger>(a: T, b: T) -> T { a.wrapping_mul(b) }
pub async fn rv_overflowing_add<T: RvInteger>(a: T, b: T) -> (T, bool) { a.overflowing_add(b) }
pub async fn rv_overflowing_sub<T: RvInteger>(a: T, b: T) -> (T, bool) { a.overflowing_sub(b) }
pub async fn rv_overflowing_mul<T: RvInteger>(a: T, b: T) -> (T, bool) { a.overflowing_mul(b) }
pub async fn rv_abs_diff<T: RvInteger>(a: T, b: T) -> u64 { a.abs_diff(b) }

pub async fn rv_checked_shl<T: RvInteger>(value: T, count: u64) -> Option<T> {
    (count < T::WIDTH).then(|| value << count)
}
pub async fn rv_checked_shr<T: RvInteger>(value: T, count: u64) -> Option<T> {
    (count < T::WIDTH).then(|| value >> count)
}
pub async fn rv_count_ones<T: RvInteger>(value: T) -> u64 { value.integer().count_ones() as u64 }
pub async fn rv_count_zeros<T: RvInteger>(value: T) -> u64 { T::WIDTH - value.integer().count_ones() as u64 }
pub async fn rv_leading_zeros<T: RvInteger>(value: T) -> u64 { value.integer().leading_zeros() as u64 - (64 - T::WIDTH) }
pub async fn rv_trailing_zeros<T: RvInteger>(value: T) -> u64 { (value.integer().trailing_zeros() as u64).min(T::WIDTH) }
pub async fn rv_reverse_bits<T: RvInteger>(value: T) -> T {
    T::rv_from_bits(value.integer().reverse_bits() >> (64 - T::WIDTH))
}
pub async fn rv_rotate_left<T: RvInteger>(value: T, count: u64) -> T {
    let n = count % T::WIDTH;
    T::rv_from_bits(value.integer() << n | value.integer() >> ((T::WIDTH - n) % T::WIDTH))
}
pub async fn rv_rotate_right<T: RvInteger>(value: T, count: u64) -> T {
    let n = count % T::WIDTH;
    T::rv_from_bits(value.integer() >> n | value.integer() << ((T::WIDTH - n) % T::WIDTH))
}

pub async fn rv_min(a: f32, b: f32) -> f32 { a.min(b) }
pub async fn rv_max(a: f32, b: f32) -> f32 { a.max(b) }
pub async fn rv_from_i64(value: i64) -> f32 { value as f32 }
pub async fn rv_saturating_int(value: f32) -> u64 { value as u64 }
pub async fn rv_saturating_i64(value: f32) -> i64 { value as i64 }

// Floating-point operations provided by std or libm.
pub async fn rv_log2_64(value: f64) -> f64 { value.log2() }
pub async fn rv_log10_64(value: f64) -> f64 { value.log10() }
pub async fn rv_ln64(value: f64) -> f64 { value.ln() }
pub async fn rv_ln_1p64(value: f64) -> f64 { value.ln_1p() }
pub async fn rv_exp64(value: f64) -> f64 { value.exp() }
pub async fn rv_exp_m1_64(value: f64) -> f64 { value.exp_m1() }
pub async fn rv_sqrt64(value: f64) -> f64 { value.sqrt() }
pub async fn rv_pow64(value: f64, exponent: f64) -> f64 { value.powf(exponent) }
pub async fn rv_round64(value: f64) -> f64 { value.round() }
pub async fn rv_floor64(value: f64) -> f64 { value.floor() }
pub async fn rv_ceil64(value: f64) -> f64 { value.ceil() }
pub async fn rv_sin64(angle: f64) -> f64 { angle.sin() }
pub async fn rv_cos64(angle: f64) -> f64 { angle.cos() }
pub async fn rv_asin64(value: f64) -> f64 { value.asin() }
pub async fn rv_acos64(value: f64) -> f64 { value.acos() }
pub async fn rv_tan64(angle: f64) -> f64 { angle.tan() }
pub async fn rv_sinh64(value: f64) -> f64 { value.sinh() }
pub async fn rv_atan2_64(y: f64, x: f64) -> f64 { y.atan2(x) }
pub async fn rv_hypot64(x: f64, y: f64) -> f64 { x.hypot(y) }
pub async fn rv_sin(angle: f32) -> f32 { angle.sin() }
pub async fn rv_cos(angle: f32) -> f32 { angle.cos() }
pub async fn rv_atan2(y: f32, x: f32) -> f32 { y.atan2(x) }
pub async fn rv_hypot(x: f32, y: f32) -> f32 { x.hypot(y) }
pub async fn rv_exp(value: f32) -> f32 { value.exp() }
pub async fn rv_exp_m1(value: f32) -> f32 { value.exp_m1() }
pub async fn rv_ln(value: f32) -> f32 { value.ln() }
pub async fn rv_ln_1p(value: f32) -> f32 { value.ln_1p() }
pub async fn rv_log2(value: f32) -> f32 { value.log2() }
pub async fn rv_log10(value: f32) -> f32 { value.log10() }
pub async fn rv_pow(value: f32, exponent: f32) -> f32 { value.powf(exponent) }
pub async fn rv_floor(value: f32) -> f32 { value.floor() }
pub async fn rv_ceil(value: f32) -> f32 { value.ceil() }
pub async fn rv_round(value: f32) -> f32 { value.round() }
pub async fn rv_rem_euclid(value: f32, divisor: f32) -> f32 { value.rem_euclid(divisor) }
pub async fn rv_rem_euclid64(value: f64, divisor: f64) -> f64 { value.rem_euclid(divisor) }
pub async fn rv_tan(angle: f32) -> f32 { angle.tan() }
pub async fn rv_asin(value: f32) -> f32 { value.asin() }
pub async fn rv_acos(value: f32) -> f32 { value.acos() }

// Text formatting requires an allocator.
/// Format a finite double with a bounded number of fractional digits.
pub async fn rv_fixed64(value: f64, places: u64) -> Option<String> {
    if !value.is_finite() || places > 18 {
        return None;
    }
    Some(format!("{value:.prec$}", prec = places as usize))
}
