// SPDX-License-Identifier: GPL-3.0-only
//! Scalar math for native and web SDKs.
#[path = "math.rs"]
mod host;
pub use host::*;

#[allow(non_snake_case, unused_parens, unused_braces)]
mod values {
    use crate as rustv_modules;
    use rustv_std::prelude::{RvAdd, RvInteger};
    include!(concat!(env!("RUSTV_CORE_DIR"), "/math.rs"));
}
pub use values::*;
