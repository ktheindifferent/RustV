// SPDX-License-Identifier: GPL-3.0-only
//! Keep the interpreter's positional calls and tagged replies on the SDK
//! JSON model. A missing optional argument has the same meaning as null.
use super::MAX_WIRE;
pub(super) use crate::json::Value;
use crate::json_scan::rustv::{self as rv, rv__Node as Node};
use std::{collections::BTreeMap, io};

impl std::ops::Index<usize> for Value {
    type Output = Self;

    fn index(&self, i: usize) -> &Self {
        static NULL: Value = rv::rv_Value { p_node: Node::v_Null };
        self.as_array().and_then(|v| v.get(i)).unwrap_or(&NULL)
    }
}

pub(super) fn array(items: Vec<Value>) -> Value {
    rv::rv_Value(Node::v_Array(rv::RvList::new(items)))
}

pub(super) fn fields<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::from(BTreeMap::from(entries.map(|(k, v)| (k.to_owned(), v))))
}

// Feed the same RustV record tokens as native JSON. No intermediate
// response tree is needed for repeated rows, tuples or tagged results.
use rv::{rv__PageAtom as Atom, rv__PageGroup as Group, rv__ReplyPart as Part};

type Written = Result<(), ()>;

pub(super) struct Output<'a> {
    buffer: &'a mut Vec<u8>,
    groups: Option<rv::RvList<Group>>,
}

impl Output<'_> {
    fn put(&mut self, token: Part) -> Written {
        let (next, data) = rv::rv__reply_part(
            self.groups.take().ok_or(())?, token, (MAX_WIRE - self.buffer.len()) as u64,
        ).map_err(|_| ())?;
        self.groups = Some(next);
        self.buffer.extend_from_slice(data.as_bytes());
        Ok(())
    }

    fn string(&mut self, mut text: &str, field: bool) -> Written {
        // Avoid expanding a large text into one temporary JSON string.
        let mut first = true;
        loop {
            let mut end = text.len().min(8192);
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            let (chunk, rest) = text.split_at(end);
            self.put(Part::v_String(chunk.to_owned(), first, rest.is_empty(), field))?;
            if rest.is_empty() {
                return Ok(());
            }
            text = rest;
            first = false;
        }
    }

    pub(super) fn field<T: Wire + ?Sized>(&mut self, name: &str, value: &T) -> Written {
        self.string(name,true)?;
        value.send(self)
    }

    pub(super) fn object(&mut self, fields: impl FnOnce(&mut Self) -> Written) -> Written {
        self.put(Part::v_Begin(true))?;
        fields(self)?;
        self.put(Part::v_End)
    }
}

pub(super) trait Wire {
    fn send(&self, out: &mut Output<'_>) -> Written;
}

impl<T: Wire + ?Sized> Wire for &T {
    fn send(&self, out: &mut Output<'_>) -> Written {
        (**self).send(out)
    }
}

impl Wire for Value {
    fn send(&self, out: &mut Output<'_>) -> Written {
        out.put(Part::v_Tree(self.clone()))
    }
}

impl Wire for str {
    fn send(&self, out: &mut Output<'_>) -> Written {
        out.string(self,false)
    }
}

impl Wire for std::path::PathBuf {
    fn send(&self, out: &mut Output<'_>) -> Written {
        self.to_str().ok_or(())?.send(out)
    }
}

impl<T: Wire> Wire for BTreeMap<String, T> {
    fn send(&self, out: &mut Output<'_>) -> Written {
        out.object(|row| {
            for (name, value) in self {
                row.field(name, value)?;
            }
            Ok(())
        })
    }
}

impl Wire for String {
    fn send(&self, out: &mut Output<'_>) -> Written {
        self.as_str().send(out)
    }
}

macro_rules! scalar {
    ($ty:ty, $value:ident, $token:expr) => {
        impl Wire for $ty {
            fn send(&self, out: &mut Output<'_>) -> Written {
                let $value = *self;
                out.put(Part::v_Atom($token))
            }
        }
    };
}
scalar!((), _unit, Atom::v_Null);
scalar!(bool, v, Atom::v_Flag(v));
scalar!(u64, v, Atom::v_Unsigned(v));
scalar!(usize, v, Atom::v_Unsigned(v as u64));
scalar!(u32, v, Atom::v_Unsigned(v.into()));
scalar!(i64, v, Atom::v_Signed(v));
scalar!(f32, v, Atom::v_Float(v.to_bits().into(), true));
scalar!(f64, v, Atom::v_Float(v.to_bits(), false));

impl<T: Wire> Wire for Option<T> {
    fn send(&self, out: &mut Output<'_>) -> Written {
        match self {
            Some(v) => v.send(out),
            None => ().send(out),
        }
    }
}

impl<T: Wire, E: Wire> Wire for Result<T, E> {
    fn send(&self, out: &mut Output<'_>) -> Written {
        out.object(|row| match self {
            Ok(value) => row.field("Ok", value),
            Err(message) => row.field("Err", message),
        })
    }
}

impl<T: Wire> Wire for [T] {
    fn send(&self, out: &mut Output<'_>) -> Written {
        out.put(Part::v_Begin(false))?;
        for item in self {
            item.send(out)?;
        }
        out.put(Part::v_End)
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn send(&self, out: &mut Output<'_>) -> Written {
        self.as_slice().send(out)
    }
}

impl<T: Wire, const N: usize> Wire for [T; N] {
    fn send(&self, out: &mut Output<'_>) -> Written {
        self.as_slice().send(out)
    }
}

macro_rules! tuple {
    ($($t:ident $index:tt),+) => {
        impl<$($t: Wire),+> Wire for ($($t,)+) {
            fn send(&self, out: &mut Output<'_>) -> Written {
                out.put(Part::v_Begin(false))?;
                $(self.$index.send(out)?;)+
                out.put(Part::v_End)
            }
        }
    }
}
tuple!(A 0, B 1);
tuple!(A 0, B 1, C 2);
tuple!(A 0, B 1, C 2, D 3);
tuple!(A 0, B 1, C 2, D 3, E 4);
tuple!(A 0, B 1, C 2, D 3, E 4, F 5);

tuple!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);

pub(super) fn encode<T: Wire>(buffer: &mut Vec<u8>, value: &T) {
    buffer.clear();
    let mut out = Output { buffer, groups: Some(rv::RvList::new(Vec::new())) };
    if value.send(&mut out).is_err() || !out.groups.is_some_and(|stack| stack.as_slice().is_empty()) {
        error_frame(buffer);
    }
}

fn error_frame(buffer: &mut Vec<u8>) {
    buffer.clear();
    buffer.extend_from_slice(br#"{"Err":"SDK result exceeds playground memory limit"}"#);
}


// Enforce the limit while writing. On error discard the incomplete frame
// before returning a complete error to the worker.
struct Buffer<'a>(&'a mut Vec<u8>);

impl io::Write for Buffer<'_> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.len() > MAX_WIRE - self.0.len() {
            return Err(io::Error::other("SDK result exceeds playground memory limit"));
        }
        self.0.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(super) fn encode_replay<T: serde::Serialize>(out: &mut Vec<u8>, value: &T) {
    out.clear();
    if crate::json::write_message(&mut Buffer(out), value).is_err() {
        out.clear();
        out.extend_from_slice(br#"{"Err":"SDK result exceeds playground memory limit"}"#);
    }
}
