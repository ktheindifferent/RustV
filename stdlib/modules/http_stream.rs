// SPDX-License-Identifier: GPL-3.0-only
// The shared clock formatter retains a named loop counter for older hosts.
#![allow(dead_code, unused_variables, unused_parens, unused_braces, non_camel_case_types, non_snake_case, non_upper_case_globals)]
use crate as rustv_modules;
use rustv_std::prelude::*;
include!(concat!(env!("RUSTV_CORE_DIR"), "/http_stream.rs"));
include!("http_stream_types.rs");

// Shared with the loopback SDK package.
#[doc(hidden)]
#[path = "http_listener.rs"]
pub mod listener;
