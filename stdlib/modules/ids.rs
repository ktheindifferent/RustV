// SPDX-License-Identifier: GPL-3.0-only
//! Typed sortable identifiers and short text identifiers.
pub use bson::oid::ObjectId;
use std::sync::Arc;

pub async fn rv_object_id() -> ObjectId {
    ObjectId::new()
}

pub async fn rv_parse_object(text: String) -> Result<ObjectId, String> {
    ObjectId::parse_str(text).map_err(|e| e.to_string())
}

pub async fn rv_object_text(value: ObjectId) -> String {
    value.to_hex()
}

pub async fn rv_object_ms(value: ObjectId) -> u64 {
    value.timestamp().timestamp_millis() as u64
}

pub async fn rv_object_bytes(value: ObjectId) -> Arc<[u8]> {
    Arc::from(value.bytes().as_slice())
}

pub async fn rv_object_from_bytes(bytes: Arc<[u8]>) -> Result<ObjectId, String> {
    let array = bytes
        .as_ref()
        .try_into()
        .map_err(|_| "expected a 12-byte ObjectId")?;
    Ok(ObjectId::from_bytes(array))
}

mod generated {
    #![allow(dead_code, unused_braces, unused_parens, non_snake_case, non_camel_case_types)]
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/ids.rs"));
}
pub type Ulid = generated::rv_Ulid;
pub type Sequence = generated::rv_Sequence;
pub use generated::{
    rv_nanoid, rv_nanoid_with, rv_next, rv_parse_ulid, rv_sequence, rv_ulid, rv_ulid_bytes,
    rv_ulid_from_bytes, rv_ulid_from_parts, rv_ulid_ms, rv_ulid_text,
};

pub async fn rv_cuid1() -> Result<String, String> {
    // cuid 2 returns a string directly. Keep the RustV result<text> API.
    Ok(cuid::cuid1())
}

pub async fn rv_cuid2() -> String {
    cuid::cuid2()
}

pub async fn rv_is_cuid1(text: String) -> bool {
    text.is_ascii() && cuid::is_cuid1(text)
}

pub async fn rv_is_cuid2(text: String) -> bool {
    cuid::is_cuid2(text)
}
