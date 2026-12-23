// SPDX-License-Identifier: GPL-3.0-only
//! Extended grapheme clusters, normalization and terminal column formatting.
use rustv_std::{RvList, RvSequence};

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
    pub(crate) use self::rustv::rustv_modules::text as text_values;
    pub(crate) use self::rustv::*;
}

pub type Graphemes = shared::rv_Graphemes;

impl RvSequence for Graphemes {
    type Item = String;
    fn elements(&self) -> impl Iterator<Item = String> + '_ {
        let mut start = 0;
        std::iter::from_fn(move || {
            let (value, next) = shared::rv__read_cluster(self.clone(), start)?;
            start = next;
            Some(value)
        })
    }
}

pub async fn rv_iter_graphemes(value: String) -> Graphemes {
    shared::rv_iter_graphemes(value)
}

pub async fn rv_graphemes(value: String) -> RvList<String> {
    RvList::from_shared(shared::rv_graphemes(value).into_shared())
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
    RvList::from_shared(shared::rv_words(value).into_shared())
}

pub async fn rv_word_spans(value: String) -> RvList<(u64, u64)> {
    RvList::from_shared(shared::rv_word_spans(value).into_shared())
}

pub async fn rv_sentences(value: String) -> RvList<String> {
    RvList::from_shared(shared::rv_sentences(value).into_shared())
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
    shared::rv_wrap(value, columns).map(|lines| RvList::from_shared(lines.into_shared()))
}

use super::text::View;

pub async fn rv_grapheme_views(value: View) -> RvList<View> {
    let parts = shared::rv_grapheme_views(value);
    RvList::from_shared(parts.into_shared())
}

pub async fn rv_word_views(value: View) -> RvList<View> {
    let parts = shared::rv_word_views(value);
    RvList::from_shared(parts.into_shared())
}

pub async fn rv_grapheme_view(value: View, start: u64, end: u64) -> Option<View> {
    shared::rv_grapheme_view(value, start, end)
}

pub async fn rv_split_columns(value: View, columns: u64) -> (View, View) {
    shared::rv_split_columns(value, columns)
}

#[allow(unused_parens, unused_braces, non_camel_case_types, non_snake_case)]
mod conversions {
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/unicode.rs"));
}
pub use conversions::*;
