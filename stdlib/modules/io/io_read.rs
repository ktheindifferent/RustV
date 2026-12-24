// SPDX-License-Identifier: GPL-3.0-only
//! Synchronous RustV operations run inside the worker that owns the cursor.
use crate::error::Error;
use crate::native_core::rustv::__rustv_prelude;

mod rustv_modules {
    pub(crate) use crate::error;
    pub(crate) use crate::native_core::rustv::rustv_modules::{bytes, text};
}

mod host {
    use super::Error;

    pub(super) fn rv_invalid_size(message: String) -> Error {
        Error::failure("read input", "invalid_input", message)
    }

    pub(super) fn rv_plain(issue: Error) -> String {
        issue.plain()
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/io_read.rs"));
