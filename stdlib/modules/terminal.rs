// SPDX-License-Identifier: GPL-3.0-only
//! Bind one screen size query. RustV selects the stream and formats colors.

#[allow(unused, nonstandard_style)]
mod generated {
    use crate as rustv_modules;
    use rustv_std::prelude::*;

    mod host {
        #[cfg(unix)]
        pub(super) async fn rv_dimensions(stream: u64) -> Option<(u64, u64)> {
            use rustix::termios::tcgetwinsize;
            use std::io::{self, IsTerminal};
            fn read(handle: impl std::os::fd::AsFd + IsTerminal) -> Option<(u64, u64)> {
                if !handle.is_terminal() {
                    return None;
                }
                let size = tcgetwinsize(handle).ok()?;
                Some((size.ws_col.into(), size.ws_row.into()))
            }
            match stream {
                0 => read(io::stdin()),
                1 => read(io::stdout()),
                2 => read(io::stderr()),
                _ => None,
            }
        }

        #[cfg(windows)]
        pub(super) async fn rv_dimensions(stream: u64) -> Option<(u64, u64)> {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::System::Console::{
                GetConsoleScreenBufferInfo, CONSOLE_SCREEN_BUFFER_INFO,
            };
            let handle = match stream {
                0 => std::io::stdin().as_raw_handle(),
                1 => std::io::stdout().as_raw_handle(),
                2 => std::io::stderr().as_raw_handle(),
                _ => return None,
            };
            let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
            // The process owns the standard handle. The API borrows the
            // pointer only during the call, including for redirected handles.
            if unsafe { GetConsoleScreenBufferInfo(handle, &mut info) } == 0 {
                return None;
            }
            let rect = info.srWindow;
            let width = i32::from(rect.Right) - i32::from(rect.Left) + 1;
            let height = i32::from(rect.Bottom) - i32::from(rect.Top) + 1;
            Some((width.try_into().ok()?, height.try_into().ok()?))
        }

        #[cfg(not(any(unix, windows)))]
        pub(super) async fn rv_dimensions(_: u64) -> Option<(u64, u64)> {
            None
        }
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/terminal.rs"));
}

pub use generated::{
    rv_Colors as Colors, rv_Size as Size, rv_foreground, rv_reset_foreground, rv_rgb, rv_size,
    rv_stderr_colors, rv_stdout_colors,
};
