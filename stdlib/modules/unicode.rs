// SPDX-License-Identifier: GPL-3.0-only
//! Extended grapheme clusters, normalization and terminal column formatting.
use rustv_std::{RvList, RvSequence};
use std::sync::Arc;

pub async fn rv_normalize(value: String, normalization: String) -> Result<String, String> {
    shared::rv_normalize(value, normalization)
}

pub async fn rv_is_normalized(value: String, normalization: String) -> Result<bool, String> {
    shared::rv_is_normalized(value, normalization)
}

pub async fn rv_equivalent(left: String, right: String) -> bool {
    shared::rv_equivalent(left, right)
}

#[allow(unused, nonstandard_style)]
#[forbid(unsafe_code)]
pub(crate) mod shared {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/unicode_text.rs"));

    pub(super) fn input(view: super::View) -> self::rustv_modules::text::View {
        self::rustv_modules::text::View::from_parts(view.into_parts())
    }

    pub(super) fn output(view: self::rustv_modules::text::View) -> super::View {
        super::View::from_parts(view.into_parts())
    }
}

// Share the RustV state machine with lazy iterators and borrowed views.
// A trailing control forces the final boundary, including after a CR.
fn clusters(value: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut state = shared::rv__start();
    let mut start = 0;
    value.char_indices().chain(std::iter::once((value.len(), '\0'))).filter_map(move |(at, c)| {
        state = shared::rv__advance(state, c as u64);
        if state.p_boundary && at != 0 {
            let previous = std::mem::replace(&mut start, at);
            Some((previous, &value[previous..at]))
        } else {
            None
        }
    })
}

#[derive(Clone)]
pub struct Graphemes(Arc<String>);

impl RvSequence for Graphemes {
    type Item = String;
    fn elements(&self) -> impl Iterator<Item = String> + '_ {
        clusters(&self.0).map(|(_, s)| s.to_owned())
    }
}

pub async fn rv_iter_graphemes(value: String) -> Graphemes {
    Graphemes(Arc::new(value))
}

pub async fn rv_graphemes(value: String) -> RvList<String> {
    RvList::new(shared::rv_graphemes(value).into_vec())
}

pub async fn rv_count(value: String) -> u64 {
    shared::rv_count(value)
}

pub async fn rv_at(value: String, index: u64) -> Option<String> {
    shared::rv_at(value, index)
}

pub async fn rv_reverse(value: String) -> String {
    shared::rv_reverse(value)
}

pub async fn rv_offset(value: String, index: u64) -> Option<u64> {
    shared::rv_offset(value, index)
}

pub async fn rv_index(value: String, offset: u64) -> Option<u64> {
    shared::rv_index(value, offset)
}

pub async fn rv_slice(value: String, start: u64, end: u64) -> Option<String> {
    shared::rv_slice(value, start, end)
}

pub async fn rv_replace(
    value: String,
    start: u64,
    end: u64,
    replacement: String,
) -> Option<String> {
    shared::rv_replace(value, start, end, replacement)
}

pub async fn rv_words(value: String) -> RvList<String> {
    RvList::new(shared::rv_words(value).into_vec())
}

pub async fn rv_word_spans(value: String) -> RvList<(u64, u64)> {
    RvList::new(shared::rv_word_spans(value).into_vec())
}

pub async fn rv_sentences(value: String) -> RvList<String> {
    RvList::new(shared::rv_sentences(value).into_vec())
}

pub async fn rv_width(value: String) -> u64 {
    shared::rv_width(value)
}

pub async fn rv_width_cjk(value: String) -> u64 {
    shared::rv_width_cjk(value)
}

pub async fn rv_truncate(value: String, columns: u64) -> String {
    shared::rv_truncate(value, columns)
}

pub async fn rv_ellipsize(value: String, columns: u64, marker: String) -> String {
    shared::rv_ellipsize(value, columns, marker)
}

pub async fn rv_pad(value: String, columns: u64, alignment: String) -> Result<String, String> {
    shared::rv_pad(value, columns, alignment)
}

pub async fn rv_wrap(value: String, columns: u64) -> Result<RvList<String>, String> {
    shared::rv_wrap(value, columns).map(|lines| RvList::new(lines.into_vec()))
}

use super::text::View;

pub async fn rv_grapheme_views(value: View) -> RvList<View> {
    let parts = shared::rv_grapheme_views(shared::input(value));
    RvList::from_vec(parts.into_vec().into_iter().map(shared::output).collect())
}

pub async fn rv_word_views(value: View) -> RvList<View> {
    let parts = shared::rv_word_views(shared::input(value));
    RvList::from_vec(parts.into_vec().into_iter().map(shared::output).collect())
}

pub async fn rv_grapheme_view(value: View, start: u64, end: u64) -> Option<View> {
    shared::rv_grapheme_view(shared::input(value), start, end).map(shared::output)
}

pub async fn rv_split_columns(value: View, columns: u64) -> (View, View) {
    let (head, tail) = shared::rv_split_columns(shared::input(value), columns);
    (shared::output(head), shared::output(tail))
}

#[allow(unused_parens, unused_braces, non_camel_case_types, non_snake_case)]
mod conversions {
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/unicode.rs"));
}
pub use conversions::*;
