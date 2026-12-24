// SPDX-License-Identifier: GPL-3.0-only
//! Supply complete tokens to the ordinary typed visitor. The caller owns
//! both byte budgets and the buffered decoder.
use super::Reader;
use super::{rv, Error};
use std::io::BufRead;
use std::sync::Arc;

pub(super) struct Pages<'a> {
    input: &'a mut dyn BufRead,
    pending: Vec<u8>,
    quoted: bool,
    escape: bool,
}

impl Pages<'_> {
    pub(super) fn next(&mut self) -> Result<Arc<[u8]>, Error> {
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

impl Reader<'_> {
    pub(super) fn refill(&mut self) -> Result<bool, Error> {
        let Some(pages) = &mut self.pages else {
            return Ok(false);
        };
        let data = pages.next()?;
        if data.is_empty() {
            self.pages = None;
            return Ok(false);
        }
        self.src = rv::rv__page_source(self.src.clone(), data);
        self.at = 0;
        Ok(true)
    }

    pub(super) fn walk(&mut self, mut raw: Option<&mut Vec<u8>>) -> Result<(), Error> {
        let mut state = rv::rv__start_walk();
        loop {
            let (end, next) = rv::rv__walk(self.src.clone(), self.at, state, self.pages.is_none())?;
            if let Some(ref mut bytes) = raw {
                bytes.extend_from_slice(&self.src.p_data[self.at as usize..end as usize]);
            }
            self.at = end;
            let Some(pending) = next else {
                return Ok(());
            };
            state = pending;
            self.refill()?;
        }
    }
}

#[cfg(feature = "full")]
pub(crate) fn read<T: serde::de::DeserializeOwned>(input: &mut dyn BufRead) -> Result<T, String> {
    let mut reader = Reader {
        src: rv::rv__source(String::new()),
        at: 0,
        depth: 0,
        pages: Some(Pages {
            input,
            pending: Vec::new(),
            quoted: false,
            escape: false,
        }),
    };
    reader.space().map_err(|e| e.detail)?;
    let value = T::deserialize(&mut reader).map_err(|error| {
        if error.located {
            error.detail
        } else {
            rv::rv__problem(
                reader.src.clone(),
                error.at.unwrap_or(reader.at),
                error.detail,
            )
        }
    })?;
    reader.space().map_err(|e| e.detail)?;
    rv::rv__complete(reader.src, reader.at)?;
    Ok(value)
}
