// SPDX-License-Identifier: GPL-3.0-only
//! Scalar math for native and web SDKs.
#[path = "math.rs"]
mod host;
pub use host::*;

#[allow(non_camel_case_types, non_snake_case, unused_imports, unused_parens, unused_braces)]
mod values {
    use crate as rustv_modules;
    use rustv_std::prelude::{rv_option_unwrap_or, rv_to_i64, rv_to_int, RvAdd, RvInteger};
    include!(concat!(env!("RUSTV_CORE_DIR"), "/math.rs"));
}
pub use values::*;
