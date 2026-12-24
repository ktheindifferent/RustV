// SPDX-License-Identifier: GPL-3.0-only
//! Supply the current runtime's task identity to the RustV logger.
#![allow(unused_parens, unused_braces, non_snake_case)]
use rustv_std::prelude::*;

mod host {
    pub(super) async fn rv_task_label() -> String {
        tokio::task::try_id().map_or_else(|| "main".into(), |id| id.to_string())
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/log.rs"));
