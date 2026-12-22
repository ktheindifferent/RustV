// SPDX-License-Identifier: GPL-3.0-only
//! Typed sortable identifiers and short text identifiers.
mod objects {
    #![allow(dead_code, unused_braces, unused_parens, non_snake_case, non_camel_case_types)]
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    mod host {
        use crate::task;
        use std::sync::OnceLock;

        pub(super) async fn rv_object_state() -> task::Slot<(u64, u64)> {
            static STATE: OnceLock<task::Slot<(u64, u64)>> = OnceLock::new();
            if let Some(slot) = STATE.get() {
                return slot.clone();
            }
            let first = task::rv_slot().await;
            STATE.get_or_init(|| first).clone()
        }
    }
    include!(concat!(env!("RUSTV_CORE_DIR"), "/object_id.rs"));
}
pub type ObjectId = objects::rv_ObjectId;
pub use objects::{
    rv_object_bytes, rv_object_from_bytes, rv_object_id, rv_object_ms, rv_object_text,
    rv_parse_object,
};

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
