// SPDX-License-Identifier: GPL-3.0-only
#[cfg(feature = "full")]
pub use super::json_snapshot::{rv_read_zstd, rv_store_zstd};
#[path = "json_events.rs"]
mod events;
use crate::json_scan::rustv as syntax;

include!("json_value.rs");
include!("json_typed.rs");
include!("json_stream.rs");

// Other typed formats use the same RustV field and index diagnostics.
// There is no JSON token position for an already parsed record.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn read_record<'de, T, D>(input: D) -> Result<T, String>
where
    T: serde::de::DeserializeOwned,
    D: serde::Deserializer<'de>,
{
    events::read(input).map_err(|(cause, events)| {
        syntax::rv__diagnostic(
            "$".to_owned(),
            syntax::RvList::new(events),
            cause.to_string(),
            0,
            0,
        )
    })
}

pub async fn rv_decode<T: serde::de::DeserializeOwned>(text: String) -> Result<T, String> {
    decode_json(text.as_bytes(), "$")
}
pub async fn rv_from_value<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, String> {
    read_value(serde_json::Value::from(value), "$")
}
