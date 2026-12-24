// SPDX-License-Identifier: GPL-3.0-only
pub use rustv_std::rv_sleep;

#[allow(unused, non_snake_case, unused_parens, unused_braces)]
mod clock {
    use super::rv_unix_ms;
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(env!("RUSTV_TIME_RS"));
}
pub use clock::{
    rv_format_rfc3339, rv_format_utc, rv_format_zoned, rv_now_rfc3339, rv_parse_rfc3339,
    rv_zone_offset,
};

pub async fn rv_monotonic_ms() -> u64 {
    static START: std::sync::OnceLock<tokio::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(tokio::time::Instant::now)
        .elapsed()
        .as_millis() as u64
}
pub async fn rv_unix_nanos_le() -> std::sync::Arc<[u8]> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::sync::Arc::from(nanos.to_le_bytes().as_slice())
}
pub async fn rv_unix_ms() -> Result<u64, String> {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis()
        .try_into()
        .map_err(|_| "timestamp overflow".into())
}
