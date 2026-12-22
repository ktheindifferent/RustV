// SPDX-License-Identifier: GPL-3.0-only
use std::sync::Arc;

#[path = "byte_runs.rs"]
mod runs;
pub use runs::{rv_ascii_runs, AsciiRun, AsciiRuns};

#[path = "byte_segments.rs"]
mod segments;
pub use segments::{
    rv_chunks, rv_chunks_exact, rv_first_lines, rv_iter_first_lines, rv_iter_line_range,
    rv_line_range, rv_windows, Chunks, Lines, Windows,
};

// The borrowed readers live on the host. The same RustV search runs on
// native buffers, file blocks and synchronous embeddings.
mod host {
    use super::Arc;

    pub(super) fn rv_length(data: Arc<[u8]>) -> u64 {
        data.len() as u64
    }

    pub(super) fn rv_checked_range(range: Option<Arc<[u8]>>) -> Arc<[u8]> {
        range.expect("byte range out of bounds")
    }

    pub(super) fn rv_check_width(width: u64) {
        assert!(width != 0, "window size must be non-zero");
    }
}

#[path = "byte_search.rs"]
mod search;
pub use search::*;

impl Eq for SplitPair {}

impl std::fmt::Debug for SplitPair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplitPair")
            .field("p_first", &self.p_first)
            .field("p_second", &self.p_second)
            .finish()
    }
}

/// Convert octets into a contiguous byte slice, rejecting out-of-range values.
pub async fn rv_from_octets(values: super::RvList<u64>) -> Option<Arc<[u8]>> {
    values.elements().map(|v| u8::try_from(v).ok())
        .collect::<Option<Vec<_>>>().map(Arc::from)
}

pub async fn rv_concat(a: Arc<[u8]>, b: Arc<[u8]>) -> Arc<[u8]> {
    [a.as_ref(), b.as_ref()].concat().into()
}

pub async fn rv_join(parts: super::RvList<Arc<[u8]>>, separator: Arc<[u8]>) -> Arc<[u8]> {
    let mut out = Vec::new();
    for (i, part) in parts.elements().enumerate() {
        if i != 0 {
            out.extend_from_slice(&separator);
        }
        out.extend_from_slice(&part);
    }
    out.into()
}
