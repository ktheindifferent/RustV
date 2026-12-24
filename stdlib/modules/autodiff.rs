// SPDX-License-Identifier: GPL-3.0-only
#![allow(dead_code, unused_parens, unused_braces, non_camel_case_types, non_snake_case, non_upper_case_globals)]
use crate as rustv_modules;
use rustv_std::prelude::*;
include!(concat!(env!("RUSTV_CORE_DIR"), "/autodiff.rs"));
include!("types/autodiff_types.rs");
