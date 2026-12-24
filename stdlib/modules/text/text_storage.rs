// SPDX-License-Identifier: GPL-3.0-only
//! Native storage for RustV views and builders. All offsets passed to
//! this adapter have already been checked against a live UTF-8 string.
use super::{rv__Capacity, Builder, View};
use std::convert::TryFrom as _;
use std::sync::Arc;

pub(super) fn rv_share_text(source: String, end: u64) -> View {
    debug_assert_eq!(end, source.len() as u64);
    View { backing: Arc::new(source), start: 0, end: end as usize }
}

pub(super) fn rv_region(mut value: View, first: u64, last: u64) -> View {
    debug_assert!(value.backing.get(first as usize..last as usize).is_some());
    value.start = first as usize;
    value.end = last as usize;
    value
}

pub(super) fn rv_offsets(value: View) -> (u64, u64, u64) {
    (value.start as u64, value.end as u64, value.backing.len() as u64)
}

pub(super) fn rv_load_byte(value: View, position: u64) -> u8 {
    value.backing.as_bytes()[position as usize]
}

pub(super) fn rv_take_text(value: View) -> String {
    Arc::unwrap_or_clone(value.backing)
}

pub(super) fn rv_copy_text(value: View) -> String {
    value.as_str().to_owned()
}

pub(super) fn rv_capacity(output: Builder) -> rv__Capacity {
    let storage = &output.p_value.backing;
    let used = storage.len() as u64;
    let allocated = storage.capacity() as u64;
    let shared = Arc::strong_count(storage) > 1;
    rv__Capacity { p_output: output, p_used: used, p_allocated: allocated, p_shared: shared }
}

fn edit(mut output: Builder, update: impl FnOnce(&mut String)) -> Builder {
    let text = Arc::make_mut(&mut output.p_value.backing);
    update(text);
    output.p_value.end = text.len();
    output
}

pub(super) fn rv_reserve_text(mut output: Builder, additional: u64) -> Option<Builder> {
    let count = usize::try_from(additional).ok()?;
    Arc::make_mut(&mut output.p_value.backing).try_reserve(count).ok()?;
    Some(output)
}

pub(super) fn rv_append_text(output: Builder, value: String) -> Builder {
    edit(output, |text| text.push_str(&value))
}

pub(super) fn rv_append_view(output: Builder, value: View) -> Builder {
    edit(output, |text| text.push_str(value.as_str()))
}

pub(super) fn rv_append_point(output: Builder, point: u32) -> Builder {
    edit(output, |text| text.push(char::from_u32(point).expect("validated scalar")))
}

pub(super) fn rv_shorten(output: Builder, end: u64) -> Builder {
    edit(output, |text| text.truncate(end as usize))
}

// Perform the platform-sized allocation once before copying any text.
pub(super) fn rv_repeated_space(width: u64, count: u64) -> String {
    let size = width.checked_mul(count).and_then(|n| usize::try_from(n).ok());
    String::with_capacity(size.expect("repeat count exceeds platform size"))
}

pub(super) fn rv_printable_scalar(point: u64) -> bool {
    char::from_u32(point as u32).is_some_and(|ch| ch.escape_debug().count() == 1)
}
