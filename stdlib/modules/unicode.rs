// SPDX-License-Identifier: GPL-3.0-only
//! Extended grapheme clusters, normalization and terminal column formatting.
use rustv_std::{RvList, RvSequence};
use std::sync::Arc;
use unicode_normalization::{is_nfc, is_nfd, is_nfkc, is_nfkd, UnicodeNormalization};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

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
mod breaks {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/unicode_breaks.rs"));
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

fn span(value: &str, start: u64, end: u64) -> Option<std::ops::Range<usize>> {
    let count = end.checked_sub(start)?;
    let mut offsets = clusters(value).map(|(i, _)| i).chain(std::iter::once(value.len()));
    let first = offsets.nth(start.try_into().ok()?)?;
    let last = if count == 0 {
        first
    } else {
        offsets.nth((count - 1).try_into().ok()?)?
    };
    Some(first..last)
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
    RvList::new(value.unicode_words().map(str::to_owned).collect())
}

pub async fn rv_word_spans(value: String) -> RvList<(u64, u64)> {
    RvList::new(
        value
            .unicode_word_indices()
            .map(|(i, word)| (i as u64, (i + word.len()) as u64))
            .collect(),
    )
}

pub async fn rv_sentences(value: String) -> RvList<String> {
    RvList::new(
        value
            .unicode_sentences()
            .map(|s| s.trim().to_owned())
            .collect(),
    )
}

// Measure the very same units we can split. Width is an estimate, without
// terminal escape processing, tab expansion or font shaping across clusters.
fn width(value: &str) -> u64 {
    clusters(value).map(|(_, g)| g.width() as u64).sum()
}

pub async fn rv_width(value: String) -> u64 {
    width(&value)
}

pub async fn rv_width_cjk(value: String) -> u64 {
    clusters(&value).map(|(_, g)| g.width_cjk() as u64).sum()
}

fn prefix(value: &str, mut columns: u64) -> &str {
    for (start, cluster) in clusters(value) {
        let size = cluster.width() as u64;
        if size > columns {
            return &value[..start];
        }
        columns -= size;
    }
    value
}

pub async fn rv_truncate(value: String, columns: u64) -> String {
    prefix(&value, columns).to_owned()
}

pub async fn rv_ellipsize(value: String, columns: u64, marker: String) -> String {
    if width(&value) <= columns {
        return value;
    }
    let suffix = prefix(&marker, columns);
    let mut line = prefix(&value, columns - width(suffix)).to_owned();
    line.push_str(suffix);
    line
}

pub async fn rv_pad(value: String, columns: u64, alignment: String) -> Result<String, String> {
    let spaces = columns.saturating_sub(width(&value));
    if spaces > 16 * 1024 * 1024 {
        return Err("padding exceeds 16 MiB".into());
    }
    let left = match alignment.as_str() {
        "left" => 0,
        "right" => spaces,
        "center" => spaces / 2,
        _ => return Err("expected left, center or right alignment".into()),
    };
    if spaces == 0 {
        return Ok(value);
    }
    Ok(format!(
        "{}{}{}",
        " ".repeat(left as usize),
        value,
        " ".repeat((spaces - left) as usize)
    ))
}

pub async fn rv_wrap(value: String, columns: u64) -> Result<RvList<String>, String> {
    if columns == 0 {
        return Err("line width must be positive".into());
    }
    let mut lines = Vec::new();
    let mut start = 0;
    let mut used = 0;
    for (at, cluster) in clusters(&value) {
        if matches!(cluster, "\r" | "\n" | "\r\n") {
            lines.push(value[start..at].to_owned());
            start = at + cluster.len();
            used = 0;
            continue;
        }
        let size = cluster.width() as u64;
        if used > 0 && used + size > columns {
            lines.push(value[start..at].to_owned());
            start = at;
            used = 0;
        }
        used += size;
    }
    lines.push(value[start..].to_owned());
    Ok(RvList::new(lines))
}

use super::text::View;

pub async fn rv_grapheme_views(value: View) -> RvList<View> {
    RvList::from_vec(clusters(value.as_str())
        .map(|(at, cluster)| value.part(at, at + cluster.len())).collect())
}

pub async fn rv_word_views(value: View) -> RvList<View> {
    RvList::from_vec(value.as_str().unicode_word_indices()
        .map(|(at, word)| value.part(at, at + word.len())).collect())
}

pub async fn rv_grapheme_view(value: View, start: u64, end: u64) -> Option<View> {
    let range = span(value.as_str(), start, end)?;
    Some(value.part(range.start, range.end))
}

pub async fn rv_split_columns(value: View, columns: u64) -> (View, View) {
    let data = value.as_str();
    let mut left = columns;
    let mut end = 0;
    for (_, cluster) in clusters(data) {
        let needed = cluster.width() as u64;
        if needed > left { break; }
        left -= needed;
        end += cluster.len();
    }
    (value.part(0, end), value.part(end, data.len()))
}

#[allow(unused_parens, unused_braces, non_camel_case_types, non_snake_case)]
mod conversions {
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/unicode.rs"));
}
pub use conversions::*;
