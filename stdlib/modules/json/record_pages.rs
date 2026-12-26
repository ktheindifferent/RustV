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

use super::{Item, Pack, Row, Visit};
use rv::rv__PageAtom as Atom;
use std::io::Write;

fn token(out: &mut dyn Write, text: &str) -> Result<(), String> {
    out.write_all(text.as_bytes()).map_err(|e| e.to_string())
}

// Compound types implement write directly and never arrive here.
pub(super) fn scalar(out: &mut dyn Write, value: Item) -> Result<(), String> {
    let atom = match value {
        Item::v_Unit | Item::v_Absent => Atom::v_Null,
        Item::v_Flag(v) => Atom::v_Flag(v),
        Item::v_Signed(v) => Atom::v_Signed(v),
        Item::v_Unsigned(v) => Atom::v_Unsigned(v),
        Item::v_Single(v) => Atom::v_Float(v.to_bits().into(), true),
        Item::v_Real(v) => Atom::v_Float(v.to_bits(), false),
        Item::v_String(v) => return string(out, &v),
        Item::v_Array(_) | Item::v_Table(_) => return Err("expected scalar JSON output".into()),
    };
    token(out, &rv::rv__page_atom(atom, false)?)
}

pub(super) fn string(out: &mut dyn Write, text: &str) -> Result<(), String> {
    super::super::pages::string(out, text).map_err(|e| e.to_string())
}

pub(super) struct Group<'a> {
    out: &'a mut dyn Write,
    state: rv::rv__PageGroup,
}

impl<'a> Group<'a> {
    pub(super) fn open(out: &'a mut dyn Write, object: bool) -> Result<Self, String> {
        let (state, head) = rv::rv__page_begin(object, None, false)?;
        token(out, &head)?;
        Ok(Self { out, state })
    }

    fn before(&mut self, key: bool) -> Result<(), String> {
        let (state, prefix) = rv::rv__page_before(self.state, key)?;
        self.state = state;
        token(self.out, &prefix)
    }

    pub(super) fn element(&mut self, item: &dyn Pack) -> Result<(), String> {
        self.before(false)?;
        item.write(self.out)
    }

    pub(super) fn finish(self) -> Result<(), String> {
        token(self.out, &rv::rv__page_end(self.state)?)
    }
}

impl Row for Group<'_> {
    fn field(&mut self, name: &str, value: &dyn Pack) -> Result<(), String> {
        self.before(true)?;
        string(self.out, name)?;
        self.element(value)
    }
}

pub(super) fn object(out: &mut dyn Write, fields: &dyn Visit) -> Result<(), String> {
    let mut group = Group::open(out, true)?;
    fields.visit(&mut group)?;
    group.finish()
}

pub(super) fn array<'a, T: Pack + 'a>(
    out: &mut dyn Write,
    items: impl Iterator<Item = &'a T>,
) -> Result<(), String> {
    let mut group = Group::open(out, false)?;
    for item in items {
        group.element(item)?;
    }
    group.finish()
}
