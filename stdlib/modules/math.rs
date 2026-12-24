//! Scalar operations on 64-bit integers and IEEE binary32 and binary64.

pub async fn rv_bits(value: f32) -> u64 { u64::from(value.to_bits()) }
pub async fn rv_bits64(value: f64) -> u64 { value.to_bits() }
pub async fn rv_from_bits(bits: u64) -> f32 { f32::from_bits(bits as u32) }
pub async fn rv_from_bits64(bits: u64) -> f64 { f64::from_bits(bits) }

pub(crate) mod host {
    pub(crate) async fn rv_invalid_bounds(lower: f64, upper: f64) -> f64 {
        panic!("invalid clamp bounds: {:?}..{:?}", lower, upper)
    }
}
