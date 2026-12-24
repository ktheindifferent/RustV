// SPDX-License-Identifier: GPL-3.0-only
//! Ordered list operations shared with synchronous RustV and WebAssembly.
#![allow(unused_parens, unused_braces, non_camel_case_types, non_snake_case)]
use crate as rustv_modules;
use rustv_std::prelude::*;

include!(concat!(env!("RUSTV_CORE_DIR"), "/seq.rs"));
include!("types/seq_types.rs");
