// SPDX-License-Identifier: GPL-3.0-only
//! Structured errors share their cause and retain native failures.
#![allow(non_camel_case_types)]

use crate::unicode::shared::rustv::__rustv_prelude;
use rustv_std::RvList;

mod rustv_modules {
    pub(crate) use crate::error;
}

mod host {
    use super::rustv::*;
    include!("error_host.rs");
    #[cfg(not(target_family = "wasm"))]
    include!("error_io.rs");
    #[cfg(target_family = "wasm")]
    type NativeCause = ();
}
include!(concat!(env!("RUSTV_CORE_DIR"), "/error.rs"));
pub use host::{here, trace, Error};
pub type Location = rustv::rv_Location;

// Native Display and synchronous programs use the same RustV formatter.
// Task-based programs enter it through the ordinary asynchronous ABI.
macro_rules! forward {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $result:ty;)*) => {$(
        pub async fn $name($($arg: $ty),*) -> $result {
            rustv::$name($($arg),*)
        }
    )*};
}

forward! {
    rv_new(message: String) -> Error;
    rv_context(cause: Error, message: String) -> Error;
    rv_cause(error: Error) -> Option<Error>;
    rv_message(error: Error) -> String;
    rv_with_code(error: Error, code: String) -> Error;
    rv_code(error: Error) -> Option<String>;
    rv_kind(error: Error) -> Option<String>;
    rv_os_code(error: Error) -> Option<i64>;
    rv_find_code(error: Error, code: String) -> Option<Error>;
    rv_position(source: String, line: u64, column: u64) -> Location;
    rv_at(error: Error, location: Location) -> Error;
    rv_location(error: Error) -> Option<Location>;
    rv_root(error: Error) -> Error;
    rv_depth(error: Error) -> u64;
    rv_render(error: Error) -> String;
    rv_report(error: Error) -> String;
}

pub async fn rv_chain(error: Error) -> RvList<Error> {
    RvList::from_shared(rustv::rv_chain(error).into_shared())
}

pub async fn rv_capture<T: Clone>(outcome: Result<T, String>) -> Result<T, Error> {
    rustv::rv_capture(outcome)
}

pub async fn rv_explain<T: Clone>(outcome: Result<T, String>, message: String) -> Result<T, Error> {
    rustv::rv_explain(outcome, message)
}

pub async fn rv_into_text<T: Clone>(outcome: Result<T, Error>) -> Result<T, String> {
    rustv::rv_into_text(outcome)
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/error_context.rs"));
