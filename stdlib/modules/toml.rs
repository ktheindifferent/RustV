// SPDX-License-Identifier: GPL-3.0-only
#[cfg(not(target_family = "wasm"))]
use serde::{de::DeserializeOwned, Serialize};

#[allow(unused, nonstandard_style)]
mod syntax {
    use crate as rustv_modules;
    #[cfg(target_family = "wasm")]
    use crate::*;
    #[cfg(not(target_family = "wasm"))]
    use rustv_std::prelude::*;

    mod host {
        pub(super) async fn rv_index_limit() -> u64 {
            usize::MAX as u64
        }
        pub(super) async fn rv_number_text(value: f64) -> String {
            crate::csv_format::codec::rv__float(value.to_bits(), false)
        }
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/toml.rs"));
}
pub type Query = syntax::rv_Query;
pub type Document = syntax::rv_Document;
pub use syntax::{
    rv_document, rv_edit_table, rv_fragment, rv_get_json, rv_get_text, rv_index, rv_is_table_at,
    rv_key, rv_parse, rv_query, rv_remove, rv_render, rv_restore_entry, rv_set_json, rv_set_text,
};

#[cfg(not(target_family = "wasm"))]
pub async fn rv_decode<T: DeserializeOwned>(source: String) -> Result<T, String> {
    ::toml::from_str(&source).map_err(|e| e.to_string())
}

#[cfg(not(target_family = "wasm"))]
pub async fn rv_encode<T: Serialize>(value: T) -> Result<String, String> {
    ::toml::to_string(&value).map_err(|e| e.to_string())
}

#[cfg(not(target_family = "wasm"))]
pub async fn rv_encode_pretty<T: Serialize>(value: T) -> Result<String, String> {
    ::toml::to_string_pretty(&value).map_err(|e| e.to_string())
}
