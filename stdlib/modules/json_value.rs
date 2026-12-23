// SPDX-License-Identifier: GPL-3.0-only
#[allow(unused, nonstandard_style)]
mod values {
    use crate as rustv_modules;
    #[cfg(target_family = "wasm")]
    use crate::*;
    #[cfg(not(target_family = "wasm"))]
    use rustv_std::prelude::*;

    mod host {
        include!("record_values.rs");

        pub(super) async fn rv_quoted_json(value: String) -> String {
            crate::json_scan::rustv::rv__json_string(value)
        }

        pub(super) async fn rv_number_text(bits: u64, single: bool) -> String {
            crate::json_scan::rustv::rv__number(bits, single)
        }
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/json.rs"));
}

pub use values::{
    rv_encode_lines, rv_encode_pretty, rv_encode_record, rv_encode_record_pretty, rv_fixed,
    rv_number_between,
};

include!("json_model.rs");

pub async fn rv_value<T: serde::Serialize>(value: T) -> Result<Value, String> {
    serde_json::to_value(value)
        .map(Value::from)
        .map_err(|error| error.to_string())
}
