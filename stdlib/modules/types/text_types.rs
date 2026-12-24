// SPDX-License-Identifier: GPL-3.0-only
pub type Codepoints = rv_Codepoints;
pub type Lines = rv_Lines;
pub type Lowercase = rv_Lowercase;
pub type Split = rv_Split;
pub type TrimmedLines = rv_TrimmedLines;
pub type Uppercase = rv_Uppercase;
pub type Words = rv_Words;
pub type SplitPair = rv_SplitPair;

impl Eq for SplitPair {}

impl std::fmt::Debug for SplitPair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplitPair")
            .field("p_first", &self.p_first)
            .field("p_second", &self.p_second)
            .finish()
    }
}

// The SDK and the synchronous Unicode algorithms share the same range.
// Splits, trims and grapheme views keep the original backing allocation.
#[derive(Clone)]
pub struct View {
    backing: std::sync::Arc<String>,
    start: usize,
    end: usize,
}

impl View {
    pub(crate) fn whole(backing: std::sync::Arc<String>) -> Self {
        Self {
            start: 0,
            end: backing.len(),
            backing,
        }
    }

    pub(crate) fn into_text(self) -> String {
        if self.start == 0 && self.end == self.backing.len() {
            std::sync::Arc::unwrap_or_clone(self.backing)
        } else {
            self.as_str().to_owned()
        }
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.backing[self.start..self.end]
    }

    // Generated code can borrow a stable receiver for these reads.
    #[doc(hidden)]
    #[inline]
    pub fn byte_len(&self) -> u64 {
        (self.end - self.start) as u64
    }

    #[doc(hidden)]
    #[inline]
    pub fn read_byte(&self, index: u64) -> Option<u8> {
        self.as_str()
            .as_bytes()
            .get(usize::try_from(index).ok()?)
            .copied()
    }

    #[doc(hidden)]
    #[inline]
    pub fn read_scalar(&self, offset: u64) -> Option<u32> {
        self.as_str()
            .get(usize::try_from(offset).ok()?..)?
            .chars()
            .next()
            .map(u32::from)
    }

    // Internal callers have already checked both UTF-8 boundaries.
    pub(crate) fn part(&self, start: usize, end: usize) -> Self {
        debug_assert!(self.as_str().get(start..end).is_some());
        Self {
            backing: self.backing.clone(),
            start: self.start + start,
            end: self.start + end,
        }
    }
}

impl PartialEq for View {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}
impl Eq for View {}
