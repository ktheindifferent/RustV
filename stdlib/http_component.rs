// SPDX-License-Identifier: GPL-3.0-only
//! Reuse the installed modules, including the kit's task and JSON types.
//! Only applications importing std http link this additional library.
pub use rustv_modules::*;
use rustv_modules::task as task_channels;
use rustv_std::prelude::TaskFuture;

#[path = "modules/http.rs"]
pub mod http;
