// SPDX-License-Identifier: GPL-3.0-only
//! Bridge Gitbox workers to the RustV record and JSON implementations.
//! These calls run only on blocking workers.
use rustv_modules::json::{self, Value};
use rustv_std::block_on;

#[allow(unused, nonstandard_style)]
pub(super) mod records {
    use rustv_std::prelude::*;
    include!(env!("RUSTV_GITBOX_METADATA_RS"));
}

pub(super) fn parse(data: Vec<u8>) -> Result<Value, String> {
    block_on(json::rv_parse_bytes(data.into()))
}

pub(super) fn decode<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, String> {
    block_on(json::rv_decode(text.to_owned()))
}

pub(super) fn encode<T: Clone + serde::Serialize + serde::de::DeserializeOwned>(
    record: T,
) -> Result<String, String> {
    block_on(json::rv_encode_record(record))
}
