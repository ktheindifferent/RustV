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

        pub(super) async fn rv_dynamic_record(value: crate::json::Value) -> super::rv__Record {
            rv_serialized(value)
                .await
                .expect("a JSON value is a serializable record")
        }

        pub(super) async fn rv_quoted_json(value: String) -> String {
            crate::json_scan::rustv::rv__json_string(value)
        }

        pub(super) async fn rv_float_digits(bits: u64, single: bool) -> String {
            crate::csv_format::codec::rv__float(bits, single)
        }
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/json.rs"));
}

pub use values::{
    rv_encode, rv_encode_lines, rv_encode_pretty, rv_encode_record, rv_encode_record_pretty,
    rv_fixed, rv_number_between,
};

pub type Value = serde_json::Value;
pub async fn rv_value<T: serde::Serialize>(value: T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| error.to_string())
}

pub async fn rv_is_null(value: Value) -> bool {
    value.is_null()
}
