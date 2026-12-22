// SPDX-License-Identifier: GPL-3.0-only
//! Bind a RustV replacement plan to its original spelling and reuse it
//! across matches and records. Text and bytes share the same capture rules.
#[cfg(not(target_family = "wasm"))]
use std::borrow::Cow;
use std::ops::{Index, Range};

#[allow(unused_parens, unused_braces)]
mod quoting {
    use rustv_std::prelude::try_push_codepoint;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/regex.rs"));
}
pub use quoting::rv_escape;

#[allow(unused, nonstandard_style)]
mod syntax {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/regex_template.rs"));
}
use syntax::rv_Piece as Piece;

pub(crate) struct Template<'r, T: ?Sized> {
    raw: &'r T,
    plan: Vec<Piece>,
}

impl<'r, T> Template<'r, T>
where
    T: AsRef<[u8]> + Index<Range<usize>, Output = T> + ?Sized,
{
    pub(crate) fn new(raw: &'r T, literal: bool) -> Self {
        let bytes = raw.as_ref();
        let plan = if literal || !bytes.contains(&b'$') {
            Vec::new()
        } else {
            syntax::rv_replacement(bytes.into(), bytes.len() as u64).into_vec()
        };
        Self { raw, plan }
    }

    fn parts<'a>(
        &'a self,
        group: impl Fn(usize) -> Option<&'a T> + 'a,
        name: impl Fn(&str) -> Option<&'a T> + 'a,
    ) -> impl Iterator<Item = &'a T> + 'a {
        let raw = self.raw;
        self.plan
            .is_empty()
            .then_some(raw)
            .into_iter()
            .chain(self.plan.iter().filter_map(move |part| match *part {
                Piece::v_Literal(start, end) => Some(&raw[start as usize..end as usize]),
                Piece::v_Group(index) => usize::try_from(index).ok().and_then(&group),
                Piece::v_Name(start, end) => {
                    let bytes = &raw.as_ref()[start as usize..end as usize];
                    std::str::from_utf8(bytes).ok().and_then(&name)
                }
            }))
    }
}

impl Template<'_, str> {
    pub(crate) fn text<'a>(
        &'a self,
        caps: &'a regex::Captures<'_>,
    ) -> impl Iterator<Item = &'a str> + 'a {
        self.parts(
            |i| caps.get(i).map(|m| m.as_str()),
            |name| caps.name(name).map(|m| m.as_str()),
        )
    }
}

#[cfg(not(target_family = "wasm"))]
impl regex::Replacer for &Template<'_, str> {
    fn replace_append(&mut self, caps: &regex::Captures<'_>, dst: &mut String) {
        for part in self.text(caps) {
            dst.push_str(part);
        }
    }

    fn no_expansion(&mut self) -> Option<Cow<'_, str>> {
        self.plan.is_empty().then_some(Cow::Borrowed(self.raw))
    }
}

#[cfg(not(target_family = "wasm"))]
impl regex::bytes::Replacer for &Template<'_, [u8]> {
    fn replace_append(&mut self, caps: &regex::bytes::Captures<'_>, dst: &mut Vec<u8>) {
        for part in self.parts(
            |i| caps.get(i).map(|m| m.as_bytes()),
            |name| caps.name(name).map(|m| m.as_bytes()),
        ) {
            dst.extend_from_slice(part);
        }
    }

    fn no_expansion(&mut self) -> Option<Cow<'_, [u8]>> {
        self.plan.is_empty().then_some(Cow::Borrowed(self.raw))
    }
}
