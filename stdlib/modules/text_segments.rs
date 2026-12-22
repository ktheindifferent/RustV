use rustv_std::{RvList, RvSequence};
use std::sync::Arc;

#[derive(Clone)]
pub struct Lines(Arc<String>);

impl RvSequence for Lines {
    type Item = String;

    fn elements(&self) -> impl Iterator<Item = String> + '_ {
        self.0.lines().map(str::to_owned)
    }
}

pub async fn rv_iter_lines(source: String) -> Lines {
    Lines(Arc::new(source))
}

#[derive(Clone)]
pub struct Codepoints(Arc<String>);

impl RvSequence for Codepoints {
    type Item = u64;

    fn elements(&self) -> impl Iterator<Item = u64> + '_ {
        self.0.chars().map(u64::from)
    }
}

pub async fn rv_iter_codepoints(source: String) -> Codepoints {
    Codepoints(Arc::new(source))
}

/// Per-scalar casing retains expansions without allocating the mapped string.
/// Whole-string casing (notably final sigma) is available through rv_lower.
#[derive(Clone)]
pub struct Lowercase(Arc<String>);

impl RvSequence for Lowercase {
    type Item = u64;

    fn elements(&self) -> impl Iterator<Item = u64> + '_ {
        self.0.chars().flat_map(char::to_lowercase).map(u64::from)
    }
}

pub async fn rv_iter_lowercase(source: String) -> Lowercase {
    Lowercase(Arc::new(source))
}

#[derive(Clone)]
pub struct Uppercase(Arc<String>);

impl RvSequence for Uppercase {
    type Item = u64;

    fn elements(&self) -> impl Iterator<Item = u64> + '_ {
        self.0.chars().flat_map(char::to_uppercase).map(u64::from)
    }
}

pub async fn rv_iter_uppercase(source: String) -> Uppercase {
    Uppercase(Arc::new(source))
}

#[derive(Clone)]
pub struct Words(Arc<String>);

impl RvSequence for Words {
    type Item = String;

    fn elements(&self) -> impl Iterator<Item = String> + '_ {
        self.0.split_whitespace().map(str::to_owned)
    }
}

pub async fn rv_iter_words(source: String) -> Words {
    Words(Arc::new(source))
}

#[derive(Clone)]
pub struct Split(Arc<(String, String)>);

impl RvSequence for Split {
    type Item = String;

    fn elements(&self) -> impl Iterator<Item = String> + '_ {
        let (source, separator) = self.0.as_ref();
        source.split(separator).map(str::to_owned)
    }
}

pub async fn rv_iter_split(source: String, separator: String) -> Split {
    Split(Arc::new((source, separator)))
}

/// Split Unicode words and camel-case identifiers, retaining acronym boundaries.
pub async fn rv_identifier_words(value: String) -> RvList<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut chars = value.chars().peekable();
    let mut previous = None::<char>;
    while let Some(ch) = chars.next() {
        let boundary = ch.is_uppercase()
            && previous.is_some_and(|p| {
                p.is_lowercase()
                    || p.is_uppercase() && chars.peek().is_some_and(|next| next.is_lowercase())
            });
        if (!ch.is_alphanumeric() || boundary) && !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
        if ch.is_alphanumeric() {
            current.extend(ch.to_lowercase());
        }
        previous = Some(ch);
    }
    if !current.is_empty() {
        words.push(current);
    }
    RvList::new(words)
}

/// A reusable view over nonblank lines. Only yielded strings are copied.
#[derive(Clone)]
pub struct TrimmedLines(Arc<String>);

impl RvSequence for TrimmedLines {
    type Item = String;

    fn elements(&self) -> impl Iterator<Item = String> + '_ {
        self.0.lines().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned)
    }
}

pub async fn rv_iter_trimmed_lines(source: String) -> TrimmedLines {
    TrimmedLines(Arc::new(source))
}
