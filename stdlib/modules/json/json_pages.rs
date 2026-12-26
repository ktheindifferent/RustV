// SPDX-License-Identifier: GPL-3.0-only
//! Supply complete tokens to the ordinary typed visitor. The caller owns
//! both byte budgets and the buffered decoder.
use super::syntax as rv;
use std::io::BufRead;
use std::sync::Arc;

pub(super) struct Pages<'a> {
    input: &'a mut dyn BufRead,
    pending: Vec<u8>,
    quoted: bool,
    escape: bool,
}

impl<'a> Pages<'a> {
    #[cfg(feature = "full")]
    pub(super) fn new(input: &'a mut dyn BufRead) -> Self {
        Self {
            input,
            pending: Vec::new(),
            quoted: false,
            escape: false,
        }
    }

    pub(super) fn next(&mut self) -> Result<Arc<[u8]>, String> {
        loop {
            let block: Arc<[u8]> = self.input.fill_buf().map_err(|e| e.to_string())?.into();
            if block.is_empty() {
                // Give even an unfinished token to the scanner at EOF.
                return Ok(std::mem::take(&mut self.pending).into());
            }
            self.input.consume(block.len());
            let (cut, quoted, escape) = rv::rv__page_cut(block.clone(), self.quoted, self.escape);
            self.quoted = quoted;
            self.escape = escape;
            let end = cut as usize;
            if end == block.len() && self.pending.is_empty() {
                return Ok(block);
            }
            if end == 0 {
                self.pending.extend_from_slice(&block);
                continue;
            }
            let mut page = std::mem::take(&mut self.pending);
            page.extend_from_slice(&block[..end]);
            self.pending.extend_from_slice(&block[end..]);
            return Ok(page.into());
        }
    }
}

// Use the same bounded pieces for host and directly bound strings.
pub(super) fn string(out: &mut dyn std::io::Write, mut text: &str) -> std::io::Result<()> {
    let mut first = true;
    loop {
        // Bound both the owned input and the escaped output. A
        // codepoint split across slices must be quoted only once.
        let mut end = text.len().min(8192);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let (part, rest) = text.split_at(end);
        out.write_all(rv::rv__json_piece(part.to_owned(), first, rest.is_empty()).as_bytes())?;
        if rest.is_empty() {
            return Ok(());
        }
        first = false;
        text = rest;
    }
}
