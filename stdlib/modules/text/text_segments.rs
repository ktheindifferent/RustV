use rustv_std::RvSequence;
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

fn mapped(ch: char, upper: bool) -> impl Iterator<Item = u64> {
    let (a, b, c) = super::rv__case_one(u64::from(ch), upper);
    IntoIterator::into_iter([a, b, c]).take_while(|&code| code < 0x110000)
}

/// Per-scalar casing retains expansions without allocating the mapped string.
/// Whole-string casing (notably final sigma) is available through rv_lower.
#[derive(Clone)]
pub struct Lowercase(Arc<String>);

impl RvSequence for Lowercase {
    type Item = u64;

    fn elements(&self) -> impl Iterator<Item = u64> + '_ {
        self.0.chars().flat_map(|ch| mapped(ch, false))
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
        self.0.chars().flat_map(|ch| mapped(ch, true))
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
