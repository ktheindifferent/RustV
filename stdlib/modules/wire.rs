// SPDX-License-Identifier: GPL-3.0-only
#![allow(dead_code, unused_parens, unused_braces, non_upper_case_globals, non_camel_case_types, non_snake_case)]
use crate as rustv_modules;
use rustv_std::prelude::*;
include!(concat!(env!("RUSTV_CORE_DIR"), "/wire.rs"));
include!("types/wire_types.rs");
