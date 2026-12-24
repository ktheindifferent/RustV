// SPDX-License-Identifier: GPL-3.0-only
#[path = "bytes/byte_storage.rs"]
mod host;
#[path = "bytes/byte_segments.rs"]
mod segments;
pub use segments::{Chunks, Lines, Windows};

#[path = "bytes/byte_search.rs"]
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
