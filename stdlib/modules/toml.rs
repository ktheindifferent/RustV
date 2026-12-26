// SPDX-License-Identifier: GPL-3.0-only

#[allow(unused, nonstandard_style)]
mod syntax {
    use crate as rustv_modules;
    #[cfg(target_family = "wasm")]
    use crate::*;
    #[cfg(not(target_family = "wasm"))]
    use rustv_std::prelude::*;

    mod host {
        include!("json/record_values.rs");
        include!("json/record_nodes.rs");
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
#[cfg(not(target_family = "wasm"))]
pub use syntax::{rv_decode, rv_encode, rv_encode_pretty};
pub use syntax::{
    rv_document, rv_edit_table, rv_fragment, rv_get_json, rv_get_text, rv_index, rv_is_table_at,
    rv_key, rv_parse, rv_query, rv_remove, rv_render, rv_restore_entry, rv_set_json, rv_set_text,
};
