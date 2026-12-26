// SPDX-License-Identifier: GPL-3.0-only
#[cfg(feature = "full")]
pub use super::json_snapshot::{rv_read_zstd, rv_store_zstd};
#[path = "json/json_events.rs"]
mod events;
use crate::json_scan::rustv as syntax;

// Generated RustV code asks the SDK for the two directions together.
// On native hosts an existing Serde type already satisfies the bound.
#[doc(hidden)]
pub trait Record: serde::Serialize + serde::de::DeserializeOwned {}
impl<T: serde::Serialize + serde::de::DeserializeOwned> Record for T {}

#[doc(hidden)]
#[path = "json/record_field.rs"]
pub mod record;

#[doc(hidden)]
#[path = "json/replay.rs"]
pub mod replay;

include!("json/json_value.rs");
include!("json/json_typed.rs");
include!("json/json_stream.rs");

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
