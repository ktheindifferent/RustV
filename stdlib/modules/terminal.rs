// SPDX-License-Identifier: GPL-3.0-only
//! Terminal capability detection and ANSI foreground sequences. An application
//! chooses whether to emit them, even when output is redirected.
use supports_color::Stream;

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

#[derive(Clone)]
pub struct Colors {
    pub p_basic: bool,
    pub p_palette: bool,
    pub p_truecolor: bool,
}

fn colors_for(stream: Stream) -> Colors {
    let level = supports_color::on(stream);
    Colors {
        p_basic: level.is_some_and(|c| c.has_basic),
        p_palette: level.is_some_and(|c| c.has_256),
        p_truecolor: level.is_some_and(|c| c.has_16m),
    }
}

pub async fn rv_stdout_colors() -> Colors {
    colors_for(Stream::Stdout)
}

pub async fn rv_stderr_colors() -> Colors {
    colors_for(Stream::Stderr)
}

#[allow(unused, non_snake_case)]
mod generated {
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/terminal.rs"));
}
pub use generated::{rv_foreground, rv_reset_foreground, rv_rgb};
