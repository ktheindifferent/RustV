// SPDX-License-Identifier: GPL-3.0-only
//! URL adapters for native and WebAssembly callers.
#[allow(
    dead_code,
    unused_imports,
    non_camel_case_types,
    non_snake_case,
    unused_parens,
    unused_braces
)]
mod literal {
    use crate as rustv_modules;
    #[cfg(target_family = "wasm")]
    use crate::*;
    #[cfg(not(target_family = "wasm"))]
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/url.rs"));
}

pub type Ip = literal::rv_Ip;
pub type Network = literal::rv_Network;
pub use literal::{
    rv_contains_ip, rv_contains_network, rv_decode_segment, rv_ip, rv_network, rv_segment,
};

mod host {
    pub(super) fn rv_nfc(value: String) -> String {
        crate::unicode::shared::rv_normalize(value, "nfc".into()).expect("NFC is supported")
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/url_scope.rs"));

pub type Value = rustv::rv_Value;

pub async fn rv_parse(text: String) -> Result<Value, String> {
    rustv::rv_parse(text)
}

pub async fn rv_resolve(base: Value, path: String) -> Result<Value, String> {
    rustv::rv_resolve(base, path)
}

pub async fn rv_host(value: Value) -> Option<String> {
    rustv::rv_host(value)
}

pub async fn rv_text(value: Value) -> String {
    rustv::rv_text(value)
}

pub async fn rv_scoped(base: String, current: String, target: String) -> Result<String, String> {
    rustv::rv_scoped(base, current, target)
}
