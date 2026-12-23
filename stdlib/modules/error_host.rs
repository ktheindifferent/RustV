// SPDX-License-Identifier: GPL-3.0-only
// The error's RustV detail and native failure have the same lifetime.
// Only the outer layer changes when a caller attaches a code or site.
use std::fmt;
use std::sync::Arc;

#[derive(Clone)]
pub struct Error(Arc<Layer>);

struct Layer {
    detail: rv__Detail,
    system: Option<Arc<std::io::Error>>,
}

impl Drop for Layer {
    // Unlink unique causes iteratively. A shared tail still belongs to
    // its other owners and will be visited when the last owner exits.
    fn drop(&mut self) {
        let mut next = self.detail.p_cause.take();
        while let Some(Error(shared)) = next {
            let Some(mut layer) = Arc::into_inner(shared) else {
                break;
            };
            next = layer.detail.p_cause.take();
        }
    }
}

pub(super) fn rv_detail(error: Error) -> rv__Detail {
    error.0.detail.clone()
}

pub(super) fn rv_store(detail: rv__Detail, original: Option<Error>) -> Error {
    let system = original.and_then(|error| error.0.system.clone());
    Error(Arc::new(Layer { detail, system }))
}

impl From<String> for Error {
    fn from(message: String) -> Self {
        rv_new(message)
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
        let os = cause.raw_os_error().map(i64::from);
        let detail = rv__Detail(message, None, Some(kind.into()), os, None, None);
        let root = Error(Arc::new(Layer {
            detail,
            system: Some(Arc::new(cause)),
        }));
        rv_context(root, operation.to_owned())
    }

    pub(crate) fn failure(operation: &str, kind: &'static str, message: impl Into<String>) -> Self {
        let detail = rv__Detail(message.into(), None, Some(kind.into()), None, None, None);
        rv_context(rv_store(detail, None), operation.to_owned())
    }

    pub(crate) fn plain(self) -> String {
        rv_message(rv_root(self))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(&rv_report(self.clone()))
    }
}

impl Eq for rv_Location {}

// The compiler supplies a constant site. Only materialize the location
// when the result contains an error.
pub fn here(site: (&str, u64, u64)) -> rv_Location {
    rv_position(site.0.to_owned(), site.1, site.2)
}

pub fn trace<T>(
    outcome: Result<T, Error>,
    message: String,
    site: (&str, u64, u64),
) -> Result<T, Error> {
    outcome.map_err(|cause| rv_at(rv_context(cause, message), here(site)))
}
