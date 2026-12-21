// SPDX-License-Identifier: GPL-3.0-only
//! Structured errors share immutable causes and preserve the original failure.

use rustv_std::RvList;
use std::fmt::{self, Write};
use std::sync::Arc;

#[derive(Clone, PartialEq, Eq)]
pub struct Location {
    pub p_source: String,
    pub p_line: u64,
    pub p_column: u64,
}

#[derive(Clone)]
pub struct Error(Arc<Layer>);

#[derive(Clone)]
struct Layer {
    message: String,
    code: Option<String>,
    kind: Option<&'static str>,
    system: Option<Arc<std::io::Error>>,
    location: Option<Location>,
    cause: Option<Error>,
}

impl Drop for Layer {
    // A loop can attach thousands of contexts. Unlink unique causes without
    // recursion, stopping as soon as another error still owns the remainder.
    fn drop(&mut self) {
        let mut next = self.cause.take();
        while let Some(Error(shared)) = next {
            let Some(mut layer) = Arc::into_inner(shared) else {
                break;
            };
            next = layer.cause.take();
        }
    }
}

impl From<String> for Error {
    fn from(message: String) -> Self {
        Self(Arc::new(Layer {
            message,
            code: None,
            kind: None,
            system: None,
            location: None,
            cause: None,
        }))
    }
}

impl Error {
    pub(crate) fn native(operation: &str, cause: std::io::Error) -> Self {
        Self::system(operation, cause.to_string(), cause)
    }

    pub(crate) fn system(operation: &str, message: String, cause: std::io::Error) -> Self {
        use std::io::ErrorKind::*;
        let kind = match cause.kind() {
            NotFound => "not_found",
            PermissionDenied => "permission_denied",
            ConnectionRefused => "connection_refused",
            ConnectionReset => "connection_reset",
            ConnectionAborted => "connection_aborted",
            NotConnected => "not_connected",
            AddrInUse => "address_in_use",
            AddrNotAvailable => "address_unavailable",
            BrokenPipe => "broken_pipe",
            AlreadyExists => "already_exists",
            WouldBlock => "would_block",
            InvalidInput => "invalid_input",
            InvalidData => "invalid_data",
            TimedOut => "timed_out",
            WriteZero => "write_zero",
            Interrupted => "interrupted",
            Unsupported => "unsupported",
            UnexpectedEof => "unexpected_eof",
            OutOfMemory => "out_of_memory",
            IsADirectory => "is_directory",
            NotADirectory => "not_directory",
            ReadOnlyFilesystem => "read_only",
            StorageFull => "storage_full",
            _ => "other",
        };
        let mut root = Self::from(message);
        let layer = Arc::make_mut(&mut root.0);
        layer.system = Some(Arc::new(cause));
        layer.kind = Some(kind);
        root.context(operation.to_owned(), None)
    }

    pub(crate) fn failure(operation: &str, kind: &'static str, message: impl Into<String>) -> Self {
        let mut root = Self::from(message.into());
        Arc::make_mut(&mut root.0).kind = Some(kind);
        root.context(operation.to_owned(), None)
    }

    // Keep established text-returning entry points byte-for-byte compatible.
    pub(crate) fn plain(self) -> String {
        self.layers().last().unwrap().0.message.clone()
    }

    fn context(self, message: String, location: Option<Location>) -> Self {
        Self(Arc::new(Layer {
            message,
            code: None,
            kind: None,
            system: None,
            location,
            cause: Some(self),
        }))
    }

    fn layers(&self) -> impl Iterator<Item = &Self> {
        std::iter::successors(Some(self), |error| error.0.cause.as_ref())
    }

    fn format(&self, output: &mut impl Write, separator: &str) -> fmt::Result {
        for (index, error) in self.layers().enumerate() {
            if index > 0 {
                output.write_str(separator)?;
            }
            if let Some(code) = &error.0.code {
                write!(output, "[{code}] ")?;
            }
            output.write_str(&error.0.message)?;
            if let Some(place) = &error.0.location {
                write!(output, " at {}", place.p_source)?;
                if place.p_line > 0 {
                    write!(output, ":{}", place.p_line)?;
                    if place.p_column > 0 {
                        write!(output, ":{}", place.p_column)?;
                    }
                }
            }
        }
        Ok(())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.format(output, ": ")
    }
}

pub async fn rv_report(error: Error) -> String {
    error.to_string()
}

pub async fn rv_render(error: Error) -> String {
    let mut out = String::new();
    error.format(&mut out, "\n  caused by ").unwrap();
    out
}

pub async fn rv_new(message: String) -> Error {
    message.into()
}

pub async fn rv_context(cause: Error, message: String) -> Error {
    cause.context(message, None)
}

pub async fn rv_cause(error: Error) -> Option<Error> {
    error.0.cause.clone()
}

pub async fn rv_message(error: Error) -> String {
    error.0.message.clone()
}

pub async fn rv_with_code(mut error: Error, code: String) -> Error {
    Arc::make_mut(&mut error.0).code = Some(code);
    error
}

pub async fn rv_kind(error: Error) -> Option<String> {
    error
        .layers()
        .find_map(|layer| layer.0.kind.map(str::to_owned))
}

pub async fn rv_os_code(error: Error) -> Option<i64> {
    error
        .layers()
        .find_map(|layer| layer.0.system.as_ref()?.raw_os_error().map(i64::from))
}

pub async fn rv_code(error: Error) -> Option<String> {
    error.0.code.clone()
}

pub async fn rv_find_code(error: Error, code: String) -> Option<Error> {
    error
        .layers()
        .find(|layer| layer.0.code.as_ref() == Some(&code))
        .cloned()
}

pub async fn rv_position(source: String, line: u64, column: u64) -> Location {
    Location {
        p_source: source,
        p_line: line,
        p_column: column,
    }
}

pub async fn rv_at(mut error: Error, location: Location) -> Error {
    Arc::make_mut(&mut error.0).location = Some(location);
    error
}

pub async fn rv_location(error: Error) -> Option<Location> {
    error.0.location.clone()
}

pub async fn rv_root(error: Error) -> Error {
    error.layers().last().unwrap().clone()
}

pub async fn rv_depth(error: Error) -> u64 {
    error.layers().count() as u64
}

pub async fn rv_chain(error: Error) -> RvList<Error> {
    RvList::from_vec(error.layers().cloned().collect())
}

pub async fn rv_capture<T>(outcome: Result<T, String>) -> Result<T, Error> {
    outcome.map_err(Error::from)
}

pub async fn rv_explain<T>(outcome: Result<T, String>, message: String) -> Result<T, Error> {
    outcome.map_err(|problem| Error::from(problem).context(message, None))
}

pub async fn rv_with_context<T>(
    outcome: Result<T, Error>,
    describe: impl AsyncFn() -> String,
) -> Result<T, Error> {
    match outcome {
        Ok(value) => Ok(value),
        Err(cause) => Err(cause.context(describe().await, None)),
    }
}

pub async fn rv_into_text<T>(outcome: Result<T, Error>) -> Result<T, String> {
    outcome.map_err(|failure| failure.to_string())
}

// The compiler supplies a constant site for error.here() and error.trace().
// Build an owned location only when it is actually needed.
pub fn here(site: (&str, u64, u64)) -> Location {
    Location {
        p_source: site.0.to_owned(),
        p_line: site.1,
        p_column: site.2,
    }
}

pub fn trace<T>(
    outcome: Result<T, Error>,
    message: String,
    site: (&str, u64, u64),
) -> Result<T, Error> {
    outcome.map_err(|cause| cause.context(message, Some(here(site))))
}
