// SPDX-License-Identifier: GPL-3.0-only
//! Contiguous storage and panic boundaries for RustV byte operations.
use std::convert::TryFrom as _;
use std::sync::Arc;

pub(super) fn rv_length(data: Arc<[u8]>) -> u64 {
    data.len() as u64
}

pub(super) fn rv_allocate(size: u64) -> Arc<[u8]> {
    vec![0; usize::try_from(size).expect("byte buffer too large")].into()
}

pub(super) fn rv_copy_bytes(mut target: Arc<[u8]>, at: u64, data: Arc<[u8]>) -> Arc<[u8]> {
    let offset = usize::try_from(at).expect("byte index exceeds platform size");
    Arc::make_mut(&mut target)[offset..][..data.len()].copy_from_slice(&data);
    target
}

pub(super) fn rv_checked_range(range: Option<Arc<[u8]>>) -> Arc<[u8]> {
    range.expect("byte range out of bounds")
}

pub(super) fn rv_check_width(width: u64) {
    assert!(width != 0, "window size must be non-zero");
}

pub(super) fn rv_segment_width(width: u64) -> u64 {
    assert!(width != 0, "byte segment width must be non-zero");
    width
}

pub(super) fn rv_fill_bytes(size: u64, read: impl Fn(u64) -> u64) -> Arc<[u8]> {
    let count = usize::try_from(size).expect("byte buffer too large");
    (0..count).map(|i| u8::try_from(read(i as u64)).expect("invalid byte")).collect()
}

pub(super) fn rv_store_text(source: Arc<[u8]>) -> Result<String, u64> {
    std::str::from_utf8(&source)
        .map(str::to_owned)
        .map_err(|error| error.valid_up_to() as u64)
}
