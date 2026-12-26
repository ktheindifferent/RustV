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

        use crate::json_scan::rustv::{rv_Value as Tree, rv__Node as Node, RvList, RvMap};

        pub(super) async fn rv_null_node() -> Tree {
            Tree(Node::v_Null)
        }

        pub(super) async fn rv_flag_node(value: bool) -> Tree {
            Tree(Node::v_Flag(value))
        }

        pub(super) async fn rv_unsigned_node(value: u64) -> Tree {
            Tree(Node::v_Unsigned(value))
        }

        pub(super) async fn rv_negative_node(value: i64) -> Tree {
            Tree(Node::v_Negative(value))
        }

        pub(super) async fn rv_real_node(value: f64) -> Tree {
            Tree(Node::v_Real(value))
        }

        pub(super) async fn rv_text_node(value: String) -> Tree {
            Tree(Node::v_String(value))
        }

        pub(super) async fn rv_array_node(items: super::RvList<Tree>) -> Tree {
            Tree(Node::v_Array(RvList::from_shared(items.into_shared())))
        }

        pub(super) async fn rv_object_node(fields: super::RvMap<String, Tree>) -> Tree {
            Tree(Node::v_Object(RvMap::from(fields.into_map())))
        }

        pub(super) async fn rv_quoted_json(value: String) -> String {
            crate::json_scan::rustv::rv__json_string(value)
        }

        pub(super) async fn rv_number_text(bits: u64, single: bool) -> String {
            crate::json_scan::rustv::rv__number(bits, single)
        }
    }

    // The worker also returns borrowed slices and tuples. Feed the
    // serializer directly into the same RustV traversal used by json.value.
    #[cfg(target_family = "wasm")]
    pub(crate) async fn message_value<T: serde::Serialize>(
        value: T,
    ) -> Result<crate::json::Value, String> {
        Ok(rv__dynamic_value(host::rv_serialized(value).await?).await)
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/json.rs"));
}

#[cfg(target_family = "wasm")]
#[allow(unused_imports)]
pub(crate) use values::message_value;

pub use values::{
    rv_encode_lines, rv_encode_pretty, rv_encode_record, rv_encode_record_pretty, rv_fixed,
    rv_number_between, rv_value,
};

include!("json_model.rs");

// Synchronous decoder shared with the Parquet worker.
#[doc(hidden)]
pub fn parse_row(source: String) -> Result<Value, String> {
    model::rv__parse_row(source)
}
