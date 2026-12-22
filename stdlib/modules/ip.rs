// SPDX-License-Identifier: GPL-3.0-only
//! Numeric addresses and URL segments for native and WebAssembly callers.
#[allow(dead_code, non_camel_case_types, non_snake_case, unused_parens, unused_braces)]
mod literal {
    use crate as rustv_modules;
    #[cfg(target_family = "wasm")]
    use crate::*;
    #[cfg(not(target_family = "wasm"))]
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/url.rs"));
}

pub type Ip = literal::rv_Ip;
pub use literal::{rv_decode_segment, rv_ip, rv_segment};
