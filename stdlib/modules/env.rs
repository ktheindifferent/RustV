// SPDX-License-Identifier: GPL-3.0-only
//! Read native environment values without a lossy text conversion.
#[allow(unused, nonstandard_style)]
mod variables {
    use crate as rustv_modules;
    use rustv_std::prelude::*;

    mod host {
        use super::rv__System as System;

        pub(super) async fn rv_system() -> System {
            if cfg!(target_os = "linux") {
                System::v_Linux
            } else if cfg!(target_os = "macos") {
                System::v_Mac
            } else if cfg!(target_os = "windows") {
                System::v_Windows
            } else {
                System::v_Other(std::env::consts::OS.into())
            }
        }

        pub(super) async fn rv_native_temp() -> std::path::PathBuf {
            std::env::temp_dir()
        }

        pub(super) async fn rv_variable(name: String) -> Option<std::path::PathBuf> {
            std::env::var_os(name).map(Into::into)
        }

        pub(super) async fn rv_identifier() -> u32 {
            std::process::id()
        }
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/env.rs"));
}

pub use variables::{rv_get, rv_os, rv_path, rv_process_id, rv_temp_dir};
