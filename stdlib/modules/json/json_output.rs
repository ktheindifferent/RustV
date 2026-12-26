// SPDX-License-Identifier: GPL-3.0-only
//! Feed snapshots, replays and browser replies to RustV's compact token writer.
//! No intermediate record tree or complete output string is built.
use crate::json_scan::rustv::{self as rv, rv__PageAtom as Atom};
use serde::{
    de::value::Error,
    ser::{self, Error as _, Serialize},
};
use std::io::Write;

pub(super) fn write<T: Serialize>(out: &mut dyn Write, value: &T) -> Result<(), String> {
    value
        .serialize(Emit {
            out,
            key: false,
            raw: false,
        })
        .map_err(|e| e.to_string())
}

fn send(out: &mut dyn Write, token: Result<String, String>) -> Result<(), Error> {
    let text = token.map_err(Error::custom)?;
    out.write_all(text.as_bytes()).map_err(Error::custom)
}

struct Emit<'a> {
    out: &'a mut dyn Write,
    key: bool,
    raw: bool,
}

struct Group<'a> {
    out: &'a mut dyn Write,
    state: rv::rv__PageGroup,
}

impl<'a> Emit<'a> {
    fn atom(self, value: Atom) -> Result<(), Error> {
        if self.raw {
            return Err(Error::custom("expected raw JSON text"));
        }
        send(self.out, rv::rv__page_atom(value, self.key))
    }

    fn open(self, object: bool, tag: Option<&str>) -> Result<Group<'a>, Error> {
        if self.raw {
            return Err(Error::custom("expected raw JSON text"));
        }
        let (state, head) =
            rv::rv__page_begin(object, tag.map(str::to_owned), self.key).map_err(Error::custom)?;
        send(self.out, Ok(head))?;
        Ok(Group {
            out: self.out,
            state,
        })
    }
}

impl Group<'_> {
    fn put<T: Serialize + ?Sized>(&mut self, value: &T, key: bool) -> Result<(), Error> {
        let (state, prefix) = rv::rv__page_before(self.state, key).map_err(Error::custom)?;
        self.state = state;
        send(self.out, Ok(prefix))?;
        value.serialize(Emit {
            out: self.out,
            key,
            raw: false,
        })
    }

    fn finish(self) -> Result<(), Error> {
        send(self.out, rv::rv__page_end(self.state))
    }
}

macro_rules! scalar {
    ($($method:ident $ty:ty => $variant:ident),*) => {$(
        fn $method(self, value: $ty) -> Result<(), Error> {
            self.atom(Atom::$variant(value.into()))
        }
    )*}
}

impl<'a> ser::Serializer for Emit<'a> {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = Group<'a>;
    type SerializeTuple = Group<'a>;
    type SerializeTupleStruct = Group<'a>;
    type SerializeTupleVariant = Group<'a>;
    type SerializeMap = Group<'a>;
    type SerializeStruct = Record<'a>;
    type SerializeStructVariant = Group<'a>;

    scalar!(
        serialize_bool bool => v_Flag,
        serialize_i8 i8 => v_Signed, serialize_i16 i16 => v_Signed,
        serialize_i32 i32 => v_Signed, serialize_i64 i64 => v_Signed,
        serialize_u8 u8 => v_Unsigned, serialize_u16 u16 => v_Unsigned,
        serialize_u32 u32 => v_Unsigned, serialize_u64 u64 => v_Unsigned
    );

    fn serialize_i128(self, v: i128) -> Result<(), Error> {
        self.atom(Atom::v_Wide(v.to_string()))
    }
    fn serialize_u128(self, v: u128) -> Result<(), Error> {
        self.atom(Atom::v_Wide(v.to_string()))
    }
    fn serialize_f32(self, v: f32) -> Result<(), Error> {
        self.atom(Atom::v_Float(v.to_bits().into(), true))
    }
    fn serialize_f64(self, v: f64) -> Result<(), Error> {
        self.atom(Atom::v_Float(v.to_bits(), false))
    }
    fn serialize_char(self, c: char) -> Result<(), Error> {
        self.serialize_str(c.encode_utf8(&mut [0; 4]))
    }
    fn serialize_str(self, mut text: &str) -> Result<(), Error> {
        if self.raw {
            return self.out.write_all(text.as_bytes()).map_err(Error::custom);
        }
        let mut first = true;
        loop {
            // Bound both the owned input and the escaped output. A
            // codepoint split across slices must be quoted only once.
            let mut end = text.len().min(8192);
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            let (part, rest) = text.split_at(end);
            send(
                self.out,
                Ok(rv::rv__json_piece(part.to_owned(), first, rest.is_empty())),
            )?;
            if rest.is_empty() {
                return Ok(());
            }
            first = false;
            text = rest;
        }
    }
    fn serialize_bytes(self, value: &[u8]) -> Result<(), Error> {
        self.collect_seq(value)
    }
    fn serialize_none(self) -> Result<(), Error> {
        self.atom(Atom::v_Null)
    }
    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<(), Error> {
        value.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), Error> {
        self.serialize_none()
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Error> {
        self.serialize_unit()
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        tag: &'static str,
    ) -> Result<(), Error> {
        self.serialize_str(tag)
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        tag: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        let mut group = self.open(true, None)?;
        group.put(tag, true)?;
        group.put(value, false)?;
        group.finish()
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Group<'a>, Error> {
        self.open(false, None)
    }
    fn serialize_tuple(self, _: usize) -> Result<Group<'a>, Error> {
        self.open(false, None)
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Group<'a>, Error> {
        self.open(false, None)
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        tag: &'static str,
        _: usize,
    ) -> Result<Group<'a>, Error> {
        self.open(false, Some(tag))
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Group<'a>, Error> {
        self.open(true, None)
    }
    fn serialize_struct(self, name: &'static str, _: usize) -> Result<Record<'a>, Error> {
        if name == RAW && !self.key && !self.raw {
            Ok(Record::Raw(Some(self.out)))
        } else {
            self.open(true, None).map(Record::Fields)
        }
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        tag: &'static str,
        _: usize,
    ) -> Result<Group<'a>, Error> {
        self.open(true, Some(tag))
    }
}

macro_rules! sequence {
    ($kind:ident, $push:ident) => {
        impl ser::$kind for Group<'_> {
            type Ok = ();
            type Error = Error;
            fn $push<T: Serialize + ?Sized>(&mut self, item: &T) -> Result<(), Error> {
                self.put(item, false)
            }
            fn end(self) -> Result<(), Error> {
                self.finish()
            }
        }
    };
}
sequence!(SerializeSeq, serialize_element);
sequence!(SerializeTuple, serialize_element);
sequence!(SerializeTupleStruct, serialize_field);
sequence!(SerializeTupleVariant, serialize_field);

impl ser::SerializeMap for Group<'_> {
    type Ok = ();
    type Error = Error;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Error> {
        self.put(key, true)
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.put(value, false)
    }
    fn end(self) -> Result<(), Error> {
        self.finish()
    }
}

impl ser::SerializeStructVariant for Group<'_> {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        name: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        self.put(name, true)?;
        self.put(value, false)
    }
    fn end(self) -> Result<(), Error> {
        self.finish()
    }
}

// RawValue's Serde representation carries one already encoded string.
// Preserve its exact spelling for native callers.
const RAW: &str = "$serde_json::private::RawValue";
enum Record<'a> {
    Fields(Group<'a>),
    Raw(Option<&'a mut dyn Write>),
}

impl ser::SerializeStruct for Record<'_> {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        name: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        match self {
            Self::Fields(group) => ser::SerializeStructVariant::serialize_field(group, name, value),
            Self::Raw(target) if name == RAW => {
                let out = target
                    .take()
                    .ok_or_else(|| Error::custom("duplicate raw JSON field"))?;
                value.serialize(Emit {
                    out,
                    key: false,
                    raw: true,
                })
            }
            Self::Raw(_) => Err(Error::custom("invalid raw JSON field")),
        }
    }
    fn end(self) -> Result<(), Error> {
        match self {
            Self::Fields(group) => group.finish(),
            Self::Raw(None) => Ok(()),
            Self::Raw(Some(_)) => Err(Error::custom("missing raw JSON field")),
        }
    }
}
