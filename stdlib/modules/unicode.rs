// SPDX-License-Identifier: GPL-3.0-only
//! Extended grapheme clusters, normalization and terminal column formatting.
use rustv_std::{RvList, RvSequence};
use std::sync::Arc;
use unicode_normalization::{is_nfc, is_nfd, is_nfkc, is_nfkd, UnicodeNormalization};

enum Form {
    Nfc,
    Nfd,
    Nfkc,
    Nfkd,
}

fn form(name: &str) -> Result<Form, String> {
    match name.to_ascii_lowercase().as_str() {
        "nfc" => Ok(Form::Nfc),
        "nfd" => Ok(Form::Nfd),
        "nfkc" => Ok(Form::Nfkc),
        "nfkd" => Ok(Form::Nfkd),
        _ => Err("expected normalization form NFC, NFD, NFKC or NFKD".into()),
    }
}

pub async fn rv_normalize(value: String, normalization: String) -> Result<String, String> {
    Ok(match form(&normalization)? {
        Form::Nfc => value.nfc().collect(),
        Form::Nfd => value.nfd().collect(),
        Form::Nfkc => value.nfkc().collect(),
        Form::Nfkd => value.nfkd().collect(),
    })
}

pub async fn rv_is_normalized(value: String, normalization: String) -> Result<bool, String> {
    Ok(match form(&normalization)? {
        Form::Nfc => is_nfc(&value),
        Form::Nfd => is_nfd(&value),
        Form::Nfkc => is_nfkc(&value),
        Form::Nfkd => is_nfkd(&value),
    })
}

pub async fn rv_equivalent(left: String, right: String) -> bool {
    left == right || left.nfd().eq(right.nfd())
}

#[allow(unused, nonstandard_style)]
#[forbid(unsafe_code)]
pub(crate) mod breaks {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/unicode_breaks.rs"));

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
    let mut state = breaks::rv__start();
    let mut start = 0;
    value.char_indices().chain(std::iter::once((value.len(), '\0'))).filter_map(move |(at, c)| {
        state = breaks::rv__advance(state, c as u64);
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
    RvList::new(breaks::rv_graphemes(value).into_vec())
}

pub async fn rv_count(value: String) -> u64 {
    breaks::rv_count(value)
}

pub async fn rv_at(value: String, index: u64) -> Option<String> {
    breaks::rv_at(value, index)
}

pub async fn rv_reverse(value: String) -> String {
    breaks::rv_reverse(value)
}

pub async fn rv_offset(value: String, index: u64) -> Option<u64> {
    breaks::rv_offset(value, index)
}

pub async fn rv_index(value: String, offset: u64) -> Option<u64> {
    breaks::rv_index(value, offset)
}

pub async fn rv_slice(value: String, start: u64, end: u64) -> Option<String> {
    breaks::rv_slice(value, start, end)
}

pub async fn rv_replace(
    value: String,
    start: u64,
    end: u64,
    replacement: String,
) -> Option<String> {
    breaks::rv_replace(value, start, end, replacement)
}

pub async fn rv_words(value: String) -> RvList<String> {
    RvList::new(breaks::rv_words(value).into_vec())
}

pub async fn rv_word_spans(value: String) -> RvList<(u64, u64)> {
    RvList::new(breaks::rv_word_spans(value).into_vec())
}

pub async fn rv_sentences(value: String) -> RvList<String> {
    RvList::new(breaks::rv_sentences(value).into_vec())
}

pub async fn rv_width(value: String) -> u64 {
    breaks::rv_width(value)
}

pub async fn rv_width_cjk(value: String) -> u64 {
    breaks::rv_width_cjk(value)
}

pub async fn rv_truncate(value: String, columns: u64) -> String {
    breaks::rv_truncate(value, columns)
}

pub async fn rv_ellipsize(value: String, columns: u64, marker: String) -> String {
    breaks::rv_ellipsize(value, columns, marker)
}

pub async fn rv_pad(value: String, columns: u64, alignment: String) -> Result<String, String> {
    breaks::rv_pad(value, columns, alignment)
}

pub async fn rv_wrap(value: String, columns: u64) -> Result<RvList<String>, String> {
    breaks::rv_wrap(value, columns).map(|lines| RvList::new(lines.into_vec()))
}

use super::text::View;

pub async fn rv_grapheme_views(value: View) -> RvList<View> {
    let parts = breaks::rv_grapheme_views(breaks::input(value));
    RvList::from_vec(parts.into_vec().into_iter().map(breaks::output).collect())
}

pub async fn rv_word_views(value: View) -> RvList<View> {
    let parts = breaks::rv_word_views(breaks::input(value));
    RvList::from_vec(parts.into_vec().into_iter().map(breaks::output).collect())
}

pub async fn rv_grapheme_view(value: View, start: u64, end: u64) -> Option<View> {
    breaks::rv_grapheme_view(breaks::input(value), start, end).map(breaks::output)
}

pub async fn rv_split_columns(value: View, columns: u64) -> (View, View) {
    let (head, tail) = breaks::rv_split_columns(breaks::input(value), columns);
    (breaks::output(head), breaks::output(tail))
}

#[allow(unused_parens, unused_braces, non_camel_case_types, non_snake_case)]
mod conversions {
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/unicode.rs"));
}
pub use conversions::*;
