// SPDX-License-Identifier: GPL-3.0-only
//! Typed, non-exiting command line parser. Keep native paths until a caller
//! explicitly requests text. Only report() performs output.
#[allow(
    dead_code,
    unused_imports,
    unused_parens,
    unused_braces,
    non_camel_case_types,
    non_snake_case
)]
mod definitions {
    use crate as rustv_modules;
    use super::host;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/cli.rs"));
}
// The playground dispatches process arguments and output in its VM.
#[cfg_attr(target_arch = "wasm32", allow(unused_imports))]
pub use definitions::{
    rv_after_help, rv_alias, rv_allow_hyphen, rv_alphabetical, rv_author, rv_child,
    rv_choice_alias, rv_choices, rv_command, rv_command_alias, rv_completion, rv_conflicts,
    rv_count, rv_default_value, rv_describe_choices, rv_display_name, rv_file, rv_fixed_width,
    rv_flag, rv_get, rv_get_int, rv_get_path, rv_has, rv_help_template, rv_help_width, rv_hidden,
    rv_hidden_command, rv_hide_choices, rv_hide_default, rv_ignore_case, rv_long_about, rv_manpage,
    rv_nonzero, rv_number, rv_numbers, rv_occurrences, rv_operand, rv_overrides, rv_parse,
    rv_parse_args, rv_path_hint, rv_paths, rv_positional, rv_range, rv_repeat, rv_report,
    rv_require_command, rv_required, rv_required_unless, rv_requires, rv_selected, rv_short_only,
    rv_subcommand, rv_summary, rv_value, rv_values, rv_visible_alias,
};
pub type Argument = definitions::rv_Argument;
pub type Command = definitions::rv_Command;
pub type Matches = definitions::rv_Matches;
pub type Diagnostic = definitions::rv_Diagnostic;

#[cfg(windows)]
#[path = "platform/windows_arguments.rs"]
mod windows_arguments;

mod host {
    use rustv_std::{worker, RvList};
    use std::{io::Write, path::PathBuf};

    pub(super) async fn rv_terminal_columns() -> Option<u64> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            crate::terminal::rv_size().await.map(|size| size.p_columns)
        }
        #[cfg(target_arch = "wasm32")]
        {
            None
        }
    }

    pub(super) async fn rv_process_arguments() -> RvList<PathBuf> {
        // Windows expansion can traverse directories. Keep it off the executor.
        #[cfg(windows)]
        let words = worker(super::windows_arguments::read).await;
        #[cfg(not(windows))]
        let words = std::env::args_os().map(PathBuf::from).collect();
        RvList::new(words)
    }

    pub(super) async fn rv_display_raw(value: PathBuf) -> String {
        value.to_string_lossy().into_owned()
    }

    // Called only for non-Unicode arguments, after RustV recognizes the
    // option. Strip its exact native prefix without recoding the value.
    pub(super) async fn rv_native_tail(value: PathBuf, prefix: String) -> PathBuf {
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            if let Some(tail) = value.as_os_str().as_bytes().strip_prefix(prefix.as_bytes()) {
                return std::ffi::OsStr::from_bytes(tail).into();
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::ffi::{OsStrExt, OsStringExt};
            let units: Vec<_> = value.as_os_str().encode_wide().collect();
            let head: Vec<_> = prefix.encode_utf16().collect();
            if let Some(tail) = units.strip_prefix(head.as_slice()) {
                return std::ffi::OsString::from_wide(tail).into();
            }
        }
        #[cfg(not(any(unix, windows)))]
        let _ = prefix;
        value
    }

    pub(super) async fn rv_write_diagnostic(message: String, stderr: bool) -> bool {
        worker(move || {
            let write = |out: &mut dyn Write| {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    crate::io::write_message(out, &message).is_ok()
                }
                // The playground has no native stream module.
                #[cfg(target_arch = "wasm32")]
                {
                    out.write_all(message.as_bytes()).and_then(|_| out.flush()).is_ok()
                }
            };
            if stderr {
                write(&mut std::io::stderr().lock())
            } else {
                write(&mut std::io::stdout().lock())
            }
        })
        .await
    }
}
