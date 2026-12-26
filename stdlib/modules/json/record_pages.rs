// SPDX-License-Identifier: GPL-3.0-only
//! Share the decoder's current page across the record reader and its
//! children. No borrow of the decoder survives a call into user code.
use super::{rv, Reader, Unpack};
use std::{cell::RefCell, io::BufRead};

pub(crate) fn read_pages<T: Unpack>(input: &mut dyn BufRead) -> Result<T, String> {
    let mut pages = super::super::pages::Pages::new(input);
    let first = rv::rv__page_source(rv::rv__source(String::new()), pages.next()?);
    let state = RefCell::new((pages, first.clone()));
    let page = |advance| {
        let mut state = state.borrow_mut();
        let (pages, active) = &mut *state;
        if advance {
            let data = pages.next()?;
            if data.is_empty() {
                return Ok(None);
            }
            *active = rv::rv__page_source(active.clone(), data);
        }
        Ok(Some(active.clone()))
    };
    let mut result = None;
    rv::rv__bind_document(first, &page, |input| {
        super::complete(Reader(input, false, &page).slot(&mut result))
    })?;
    Ok(result.expect("successful JSON snapshot read"))
}
