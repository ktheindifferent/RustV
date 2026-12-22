// SPDX-License-Identifier: GPL-3.0-only
//! Terminal capability detection and ANSI foreground sequences. An application
//! chooses whether to emit them, even when output is redirected.

#[derive(Clone)]
pub struct Size {
    pub p_columns: u64,
    pub p_rows: u64,
}

pub async fn rv_size() -> Option<Size> {
    terminal_size::terminal_size().map(|(width, height)| Size {
        p_columns: u64::from(width.0),
        p_rows: u64::from(height.0),
    })
}

#[allow(unused, nonstandard_style)]
mod generated {
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/terminal.rs"));
}
pub use generated::{
    rv_Colors as Colors, rv_foreground, rv_reset_foreground, rv_rgb, rv_stderr_colors,
    rv_stdout_colors,
};
