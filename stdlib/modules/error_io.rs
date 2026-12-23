// SPDX-License-Identifier: GPL-3.0-only
// Native file and socket adapters retain the original OS failure.
type NativeCause = Option<Arc<std::io::Error>>;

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
