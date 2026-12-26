//! Bounded, line-oriented terminal input. Prompts are flushed before reading.
use rustv_std::{prelude::TaskFuture, worker};
use std::io::{self, BufRead, Read, Write};

#[path = "io/io_handle.rs"]
mod handle;
#[path = "io/io_read.rs"]
mod read;
#[path = "io/io_write.rs"]
mod publish;
#[path = "io/io_stream.rs"]
mod stream;
pub use stream::*;
#[path = "io/io_writer.rs"]
mod writer;
pub use writer::*;

// Keep the one-shot native callback signatures, including non-Clone results.
pub use stream::rv_with_reader;
pub use writer::rv_with_writer;

fn prompted(prompt: String, secret: bool) -> Result<Option<String>, String> {
    let mut line = String::new();
    let ask = |newline, budget| {
        {
            let mut out = io::stdout().lock();
            let write = if newline {
                writeln!(out, "{prompt}")
            } else {
                out.write_all(prompt.as_bytes())
            };
            write.and_then(|_| out.flush()).map_err(|e| e.to_string())?;
        }
        io::stdin()
            .lock()
            .take(budget)
            .read_line(&mut line)
            .map(|n| n as u64)
            .map_err(|e| e.to_string())
    };
    let present = if secret {
        read::rustv::rv_secret_line(ask)?
    } else {
        read::rustv::rv_prompt_line(ask)?
    };
    Ok(present.then(|| {
        let end = read::rustv::rv__ending(line.len() as u64, |i| line.as_bytes()[i as usize].into());
        line.truncate(end as usize);
        line
    }))
}

pub fn rv_prompt_line(prompt: String) -> TaskFuture<Result<Option<String>, String>> {
    Box::pin(worker(move || prompted(prompt, false)))
}

#[cfg(unix)]
pub fn rv_secret_line(prompt: String) -> TaskFuture<Result<Option<String>, String>> {
    use rustix::termios::{self, LocalModes, OptionalActions};
    use std::io::IsTerminal;
    Box::pin(worker(move || {
        let stdin = io::stdin();
        let original = if stdin.is_terminal() {
            let settings = termios::tcgetattr(&stdin).map_err(|e| e.to_string())?;
            let mut hidden = settings.clone();
            hidden.local_modes.remove(LocalModes::ECHO);
            termios::tcsetattr(&stdin, OptionalActions::Now, &hidden).map_err(|e| e.to_string())?;
            Some(settings)
        } else {
            None
        };
        let result = prompted(prompt, true);
        if let Some(settings) = original {
            termios::tcsetattr(&stdin, OptionalActions::Now, &settings)
                .map_err(|e| e.to_string())?;
        }
        result
    }))
}

#[cfg(not(any(unix, windows)))]
pub fn rv_secret_line(_: String) -> TaskFuture<Result<Option<String>, String>> {
    Box::pin(async { Err("private terminal input currently requires Linux".into()) })
}

include!("io/io_local.rs");

#[cfg(windows)]
pub fn rv_secret_line(prompt: String) -> TaskFuture<Result<Option<String>, String>> {
    use std::io::IsTerminal;
    use windows_sys::Win32::{
        Foundation::HANDLE,
        System::Console::{
            GetConsoleMode, GetStdHandle, SetConsoleMode, ENABLE_ECHO_INPUT, STD_INPUT_HANDLE,
        },
    };
    Box::pin(worker(move || {
        struct Restore(HANDLE, u32);
        impl Drop for Restore {
            fn drop(&mut self) {
                unsafe { SetConsoleMode(self.0, self.1); }
            }
        }
        let _restore = if io::stdin().is_terminal() {
            unsafe {
                let h = GetStdHandle(STD_INPUT_HANDLE);
                let mut mode = 0;
                if GetConsoleMode(h, &mut mode) == 0
                    || SetConsoleMode(h, mode & !ENABLE_ECHO_INPUT) == 0
                {
                    return Err(io::Error::last_os_error().to_string());
                }
                Some(Restore(h, mode))
            }
        } else {
            None
        };
        prompted(prompt, true)
    }))
}

// Record literals inline the two private constructor calls.
#[allow(dead_code, unused_parens, unused_braces, unused_variables, non_camel_case_types, non_snake_case)]
pub(super) mod pipelines {
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    // These opaque types only occur in the private fields of generated records.
    pub(crate) type rv_InputHandle = super::handle::Handle<std::io::BufReader<std::fs::File>>;
    pub(crate) type rv_OutputHandle = super::handle::Handle<super::writer::Staged>;

    mod host {
        use super::rv__Channel as Channel;
        use std::io::{self, IsTerminal};

        pub(super) async fn rv_terminal(channel: Channel) -> bool {
            match channel {
                Channel::v_Input => io::stdin().is_terminal(),
                Channel::v_Output => io::stdout().is_terminal(),
                Channel::v_Diagnostic => io::stderr().is_terminal(),
            }
        }
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/io.rs"));
}
pub use pipelines::*;
