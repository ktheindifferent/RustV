// SPDX-License-Identifier: GPL-3.0-only
//! Adapt RustV byte cursors to the host's borrowed iterator interface.
use super::values::{
    rv__case_step, rv__line_step, rv__read_point, rv__split_step, rv__word_step, Codepoints,
    Lines, Lowercase, Split, TrimmedLines, Uppercase, View, Words,
};
use rustv_std::RvSequence;

fn reader(input: &str) -> impl Fn(u64) -> u64 + Copy + '_ {
    move |at| u64::from(input.as_bytes()[at as usize])
}

impl RvSequence for Codepoints {
    type Item = u64;

    fn elements(&self) -> impl Iterator<Item = u64> + '_ {
        let input = self.p_source.as_str();
        let mut pos = 0;
        std::iter::from_fn(move || {
            let (point, next) = rv__read_point(input.len() as u64, pos, reader(input))?;
            pos = next;
            Some(point)
        })
    }
}

fn mapped(source: &View, upper: bool) -> impl Iterator<Item = u64> + '_ {
    let input = source.as_str();
    let mut pos = 0;
    std::iter::from_fn(move || {
        let ((a, b, c), next) = rv__case_step(input.len() as u64, pos, upper, reader(input))?;
        pos = next;
        Some(IntoIterator::into_iter([a, b, c]).take_while(|&point| point < 0x110000))
    })
    .flatten()
}

impl RvSequence for Lowercase {
    type Item = u64;

    fn elements(&self) -> impl Iterator<Item = u64> + '_ {
        mapped(&self.p_source, false)
    }
}

impl RvSequence for Uppercase {
    type Item = u64;

    fn elements(&self) -> impl Iterator<Item = u64> + '_ {
        mapped(&self.p_source, true)
    }
}

fn slices<'a>(
    input: &'a str,
    advance: impl Fn(u64) -> Option<(u64, u64, u64)> + 'a,
) -> impl Iterator<Item = String> + 'a {
    let mut pos = 0;
    std::iter::from_fn(move || {
        let (first, end, next) = advance(pos)?;
        pos = next;
        Some(input[first as usize..end as usize].to_owned())
    })
}

impl RvSequence for Lines {
    type Item = String;

    fn elements(&self) -> impl Iterator<Item = String> + '_ {
        let input = self.p_source.as_str();
        slices(input, move |pos| rv__line_step(input.len() as u64, pos, reader(input)))
    }
}

impl RvSequence for Words {
    type Item = String;

    fn elements(&self) -> impl Iterator<Item = String> + '_ {
        let input = self.p_source.as_str();
        slices(input, move |pos| rv__word_step(input.len() as u64, pos, false, reader(input)))
    }
}

impl RvSequence for TrimmedLines {
    type Item = String;

    fn elements(&self) -> impl Iterator<Item = String> + '_ {
        let input = self.p_source.as_str();
        slices(input, move |pos| rv__word_step(input.len() as u64, pos, true, reader(input)))
    }
}

impl RvSequence for Split {
    type Item = String;

    fn elements(&self) -> impl Iterator<Item = String> + '_ {
        let input = self.p_source.as_str();
        let separator = self.p_separator.as_str();
        slices(input, move |pos| {
            rv__split_step(self.p_plan.clone(), input.len() as u64, pos, reader(input), reader(separator))
        })
    }
}
