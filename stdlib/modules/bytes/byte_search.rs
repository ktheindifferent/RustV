// SPDX-License-Identifier: GPL-3.0-only
//! Asynchronous SDK entry points for the shared synchronous implementation.
use super::{Chunks, Lines, Windows};
use rustv_std::RvList;
use std::sync::Arc;

mod generated {
    use super::super::host;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/bytes.rs"));
}
pub(super) use generated::rustv;

pub type AsciiRun = rustv::rv_AsciiRun;

#[derive(Clone)]
pub struct AsciiRuns {
    pub p_total: u64,
    pub p_entries: RvList<AsciiRun>,
}

pub async fn rv_ascii_runs(
    data: Arc<[u8]>,
    encoding: String,
    minimum: u64,
    min_alnum: u64,
    preview: u64,
    limit: u64,
    require_nonblank_preview: bool,
) -> Result<AsciiRuns, String> {
    let report = rustv::rv_ascii_runs(
        data, encoding, minimum, min_alnum, preview, limit, require_nonblank_preview,
    )?;
    Ok(AsciiRuns {
        p_total: report.p_total,
        p_entries: RvList::from_shared(report.p_entries.into_shared()),
    })
}

pub async fn rv_from_octets(values: RvList<u64>) -> Option<Arc<[u8]>> {
    rustv::rv_from_octets(rustv::RvList::from_shared(values.into_shared()))
}

pub async fn rv_concat(a: Arc<[u8]>, b: Arc<[u8]>) -> Arc<[u8]> {
    rustv::rv_concat(a, b)
}

pub async fn rv_join(parts: RvList<Arc<[u8]>>, separator: Arc<[u8]>) -> Arc<[u8]> {
    rustv::rv_join(rustv::RvList::from_shared(parts.into_shared()), separator)
}

pub async fn rv_chunks(data: Arc<[u8]>, width: u64) -> Chunks {
    rustv::rv_chunks(data, width)
}

pub async fn rv_chunks_exact(data: Arc<[u8]>, width: u64) -> Chunks {
    rustv::rv_chunks_exact(data, width)
}

pub async fn rv_windows(data: Arc<[u8]>, width: u64) -> Windows {
    rustv::rv_windows(data, width)
}

pub async fn rv_iter_first_lines(data: Arc<[u8]>, count: u64) -> Lines {
    rustv::rv_iter_first_lines(data, count)
}

pub async fn rv_iter_line_range(data: Arc<[u8]>, first: u64, last: u64) -> Lines {
    rustv::rv_iter_line_range(data, first, last)
}

pub async fn rv_first_lines(data: Arc<[u8]>, count: u64) -> RvList<Arc<[u8]>> {
    RvList::from_shared(rustv::rv_first_lines(data, count).into_shared())
}

pub async fn rv_line_range(data: Arc<[u8]>, first: u64, last: u64) -> RvList<Arc<[u8]>> {
    RvList::from_shared(rustv::rv_line_range(data, first, last).into_shared())
}

pub type SplitPair = rustv::rv_SplitPair;

pub async fn rv_len(value: Arc<[u8]>) -> u64 {
    rustv::rv_len(value)
}

pub async fn rv_plain_utf8(value: Arc<[u8]>) -> bool {
    rustv::rv_plain_utf8(value)
}

pub async fn rv_valid_utf8(value: Arc<[u8]>) -> bool {
    rustv::rv_valid_utf8(value)
}

pub async fn rv_utf8_lossy(value: Arc<[u8]>) -> String {
    rustv::rv_utf8_lossy(value)
}

pub async fn rv_get(value: Arc<[u8]>, index: u64) -> Option<u64> {
    rustv::rv_get(value, index)
}

pub async fn rv_index(value: Arc<[u8]>, index: u64) -> u64 {
    rustv::rv_index(value, index)
}

pub async fn rv_get_range(
    data: Arc<[u8]>,
    start: u64,
    end: Option<u64>,
    inclusive: bool,
) -> Option<Arc<[u8]>> {
    rustv::rv_get_range(data, start, end, inclusive)
}

pub async fn rv_index_range(
    data: Arc<[u8]>,
    start: u64,
    end: Option<u64>,
    inclusive: bool,
) -> Arc<[u8]> {
    rustv::rv_index_range(data, start, end, inclusive)
}

pub async fn rv_histogram(value: Arc<[u8]>) -> rustv_std::RvList<u64> {
    rustv_std::RvList::from_shared(rustv::rv_histogram(value).into_shared())
}

pub async fn rv_find_byte(data: Arc<[u8]>, start: u64, byte: u64) -> Option<u64> {
    rustv::rv_find_byte(data, start, byte)
}

pub async fn rv_find_not(data: Arc<[u8]>, start: u64, byte: u64) -> Option<u64> {
    rustv::rv_find_not(data, start, byte)
}

pub async fn rv_contains(value: Arc<[u8]>, byte: u64) -> bool {
    rustv::rv_contains(value, byte)
}

pub async fn rv_starts_with(value: Arc<[u8]>, prefix: Arc<[u8]>) -> bool {
    rustv::rv_starts_with(value, prefix)
}

pub async fn rv_ends_with(value: Arc<[u8]>, suffix: Arc<[u8]>) -> bool {
    rustv::rv_ends_with(value, suffix)
}

pub async fn rv_find(value: Arc<[u8]>, needle: Arc<[u8]>) -> Option<u64> {
    rustv::rv_find(value, needle)
}

pub async fn rv_rfind(value: Arc<[u8]>, needle: Arc<[u8]>) -> Option<u64> {
    rustv::rv_rfind(value, needle)
}

pub async fn rv_split_once(value: Arc<[u8]>, separator: Arc<[u8]>) -> Option<SplitPair> {
    rustv::rv_split_once(value, separator)
}

pub async fn rv_rsplit_once(value: Arc<[u8]>, separator: Arc<[u8]>) -> Option<SplitPair> {
    rustv::rv_rsplit_once(value, separator)
}

pub async fn rv_strip_prefix(value: Arc<[u8]>, prefix: Arc<[u8]>) -> Option<Arc<[u8]>> {
    rustv::rv_strip_prefix(value, prefix)
}

pub async fn rv_strip_suffix(value: Arc<[u8]>, suffix: Arc<[u8]>) -> Option<Arc<[u8]>> {
    rustv::rv_strip_suffix(value, suffix)
}

pub async fn rv_contains_window(value: Arc<[u8]>, width: u64, needle: Arc<[u8]>) -> bool {
    rustv::rv_contains_window(value, width, needle)
}

pub async fn rv_contains_any(value: Arc<[u8]>, set: Arc<[u8]>) -> bool {
    rustv::rv_contains_any(value, set)
}

pub async fn rv_all_in_set(value: Arc<[u8]>, set: Arc<[u8]>) -> bool {
    rustv::rv_all_in_set(value, set)
}

pub async fn rv_option_in_set(value: Option<u64>, set: Arc<[u8]>) -> bool {
    rustv::rv_option_in_set(value, set)
}

// A file may occupy many overlapping blocks. Prepare its delimiter once.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn finder(needle: &[u8]) -> impl Fn(&[u8]) -> Option<u64> + '_ {
    let letter = |i: u64| u64::from(needle[i as usize]);
    let plan = rustv::rv__prepare(needle.len() as u64, letter);
    move |data| {
        rustv::rv__scan(
            plan.clone(),
            data.len() as u64,
            |i| u64::from(data[i as usize]),
            |i| {
                // The scanner requests a word only for a complete group.
                let start = i as usize;
                u64::from_le_bytes(data[start..start + 8].try_into().unwrap())
            },
            letter,
        )
    }
}
