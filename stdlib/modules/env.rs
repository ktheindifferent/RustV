// SPDX-License-Identifier: GPL-3.0-only
//! Read native environment values without a lossy text conversion.
use std::path::PathBuf;

pub async fn rv_temp_dir() -> PathBuf {
    std::env::temp_dir()
}

pub async fn rv_os() -> String {
    std::env::consts::OS.into()
}

#[allow(unused, nonstandard_style)]
mod variables {
    use crate as rustv_modules;
    use rustv_std::prelude::*;

    mod host {
        pub(super) async fn rv_variable(name: String) -> Option<std::path::PathBuf> {
            std::env::var_os(name).map(Into::into)
        }

        pub(super) async fn rv_identifier() -> u32 {
            std::process::id()
        }
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/env.rs"));
}

pub use variables::{rv_get, rv_path, rv_process_id};
