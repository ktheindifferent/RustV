// SPDX-License-Identifier: GPL-3.0-only
//! Keep native error causes intact while the RustV program chooses the next operation.
use crate::error::Error;
use crate::native_core::rustv::__rustv_prelude;
use std::path::PathBuf;

mod rustv_modules {
    pub(crate) use crate::error;
}

mod host {
    use super::{Error, PathBuf};

    pub(super) fn rv_problem(operation: String, kind: String, message: String) -> Error {
        Error::failure(&operation, &kind, message)
    }

    pub(super) fn rv_shown(name: PathBuf) -> String {
        name.display().to_string()
    }

    pub(super) fn rv_plain(issue: Error) -> String {
        issue.plain()
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/io_write.rs"));
