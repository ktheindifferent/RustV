// SPDX-License-Identifier: GPL-3.0-only
//! Bind the RustV scanner to Serde's record visitors. No object is
//! collected before its visitor decides how to read each field.
use super::{model::rv__Node as Node, syntax as rv};
use serde::de::{
    self, value::StringDeserializer, DeserializeSeed, Deserializer, EnumAccess, MapAccess,
    SeqAccess, VariantAccess, Visitor,
};
use std::fmt;

#[derive(Debug)]
pub(super) struct Error {
    pub(super) detail: String,
    pub(super) located: bool,
    pub(super) at: Option<u64>,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.detail)
    }
}

impl std::error::Error for Error {}

impl de::Error for Error {
    fn custom<T: fmt::Display>(message: T) -> Self {
        Self {
            detail: message.to_string(),
            located: false,
            at: None,
        }
    }
}

// Scanner errors already include their line and byte column. A visitor's
// own error will be located from the cursor by the RustV reader.
impl From<String> for Error {
    fn from(detail: String) -> Self {
        Self {
            detail,
            located: true,
            at: None,
        }
    }
}

pub(super) struct Reader {
    pub(super) src: rv::rv__Source,
    pub(super) at: u64,
    pub(super) depth: u64,
}

impl Reader {
    fn kind(&self) -> u64 {
        rv::rv__typed_kind(self.src.clone(), self.at)
    }

    fn open(&mut self, end: u8) -> Result<(), Error> {
        self.at = rv::rv__typed_open(self.src.clone(), self.at, self.depth, end.into())?;
        self.depth += 1;
        Ok(())
    }

    fn close(&mut self, end: u8) -> Result<(), Error> {
        self.at = rv::rv__typed_close(self.src.clone(), self.at, end.into())?;
        self.depth -= 1;
        Ok(())
    }

    fn key(&mut self) -> Result<StringDeserializer<Error>, Error> {
        let (next, name) = rv::rv__typed_key(self.src.clone(), self.at)?;
        self.at = next;
        Ok(StringDeserializer::new(name))
    }

    fn colon(&mut self) -> Result<(), Error> {
        self.at = rv::rv__typed_colon(self.src.clone(), self.at)?;
        Ok(())
    }
}

struct Items<'a> {
    reader: &'a mut Reader,
    first: bool,
    ended: bool,
}

impl Items<'_> {
    fn more(&mut self, close: u8) -> Result<bool, Error> {
        let r = &mut *self.reader;
        let (at, more) = rv::rv__typed_next(r.src.clone(), r.at, close.into(), self.first)?;
        r.at = at;
        self.first = false;
        self.ended = !more;
        Ok(more)
    }

    fn finish<T>(self, opening: u64, result: Result<T, Error>) -> Result<T, Error> {
        // A visitor can reject the shape without asking for any item.
        // Once it asks past the last item (e.g. a missing field), the
        // reported column includes the closing delimiter.
        if result.is_err() {
            if self.first {
                self.reader.at = opening;
            } else if self.ended {
                self.reader.at += 1;
            }
        }
        result
    }
}

impl<'de> SeqAccess<'de> for Items<'_> {
    type Error = Error;

    fn next_element_seed<S: DeserializeSeed<'de>>(
        &mut self,
        seed: S,
    ) -> Result<Option<S::Value>, Error> {
        if !self.more(b']')? {
            return Ok(None);
        }
        seed.deserialize(&mut *self.reader).map(Some)
    }
}

impl<'de> MapAccess<'de> for Items<'_> {
    type Error = Error;

    fn next_key_seed<S: DeserializeSeed<'de>>(
        &mut self,
        seed: S,
    ) -> Result<Option<S::Value>, Error> {
        if !self.more(b'}')? {
            return Ok(None);
        }
        let first = self.reader.at;
        let (next, name) = rv::rv__typed_key(self.reader.src.clone(), first)?;
        self.reader.at = next;
        seed.deserialize(Field {
            name: name.into(),
            range: Some((&self.reader.src, first + 1, next - 1)),
        })
        .map(Some)
    }

    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, Error> {
        self.reader.colon()?;
        seed.deserialize(&mut *self.reader)
    }
}

impl<'de> Deserializer<'de> for &mut Reader {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self.kind() {
            kind @ (91 | 123) => {
                let opening = self.at;
                let close = if kind == 91 { b']' } else { b'}' };
                self.open(close)?;
                let mut items = Items {
                    reader: self,
                    first: true,
                    ended: false,
                };
                let result = if close == b']' {
                    visitor.visit_seq(&mut items)
                } else {
                    visitor.visit_map(&mut items)
                };
                let value = items.finish(opening, result)?;
                self.close(close)?;
                Ok(value)
            }
            _ => {
                let (end, item) = rv::rv__typed_item(self.src.clone(), self.at)?;
                self.at = end;
                match item.p_node {
                    Node::v_Null => visitor.visit_unit(),
                    Node::v_Flag(v) => visitor.visit_bool(v),
                    Node::v_Unsigned(v) => visitor.visit_u64(v),
                    Node::v_Negative(v) => visitor.visit_i64(v),
                    Node::v_Real(v) => visitor.visit_f64(v),
                    Node::v_String(v) => visitor.visit_string(v),
                    _ => unreachable!("containers have a separate visitor"),
                }
            }
        }
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        self.at = rv::rv__typed_ignore(self.src.clone(), self.at)?;
        visitor.visit_unit()
    }

    fn deserialize_f32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if let Some((end, number)) = rv::rv__json_single(self.src.clone(), self.at)? {
            self.at = end;
            visitor.visit_f32(number)
        } else {
            self.deserialize_any(visitor)
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if self.kind() == u64::from(b'n') {
            self.at = rv::rv__typed_item(self.src.clone(), self.at)?.0;
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        if self.kind() == 123 {
            self.open(b'}')?;
            let value = visitor.visit_enum(&mut *self)?;
            self.at = rv::rv__typed_variant_end(self.src.clone(), self.at)?;
            self.depth -= 1;
            Ok(value)
        } else {
            rv::rv__typed_variant(self.src.clone(), self.at, false)?;
            visitor.visit_enum(Tag(self.key()?))
        }
    }

    serde::forward_to_deserialize_any! {
        bool char i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f64
        str string bytes byte_buf unit unit_struct seq tuple tuple_struct
        map struct identifier
    }
}

impl<'de> EnumAccess<'de> for &mut Reader {
    type Error = Error;
    type Variant = Self;
    fn variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, Self), Error> {
        rv::rv__typed_variant(self.src.clone(), self.at, true)?;
        let name = seed.deserialize(self.key()?)?;
        self.colon()?;
        Ok((name, self))
    }
}

impl<'de> VariantAccess<'de> for &mut Reader {
    type Error = Error;
    fn unit_variant(self) -> Result<(), Error> {
        de::Deserialize::deserialize(self)
    }
    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<S::Value, Error> {
        seed.deserialize(self)
    }
    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, Error> {
        self.deserialize_tuple(len, visitor)
    }
    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_struct("", fields, visitor)
    }
}

// A bare tag has no payload in the source. Keep the variant path, but
// do not attach the tag's closing quote as a payload location.
struct Tag(StringDeserializer<Error>);
struct Bare;

impl<'de> EnumAccess<'de> for Tag {
    type Error = Error;
    type Variant = Bare;
    fn variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, Bare), Error> {
        Ok((seed.deserialize(self.0)?, Bare))
    }
}

impl<'de> VariantAccess<'de> for Bare {
    type Error = Error;
    fn unit_variant(self) -> Result<(), Error> {
        Ok(())
    }
    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, _: S) -> Result<S::Value, Error> {
        Err("invalid type: unit variant, expected newtype variant"
            .to_owned()
            .into())
    }
    fn tuple_variant<V: Visitor<'de>>(self, _: usize, _: V) -> Result<V::Value, Error> {
        Err("invalid type: unit variant, expected tuple variant"
            .to_owned()
            .into())
    }
    fn struct_variant<V: Visitor<'de>>(
        self,
        _: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Error> {
        Err("invalid type: unit variant, expected struct variant"
            .to_owned()
            .into())
    }
}

// Only object keys receive these coercions. A quoted value in a field
// must still be rejected when a number was requested.
pub(super) struct Field<'a> {
    name: std::borrow::Cow<'a, str>,
    range: Option<(&'a rv::rv__Source, u64, u64)>,
}

impl Field<'_> {
    fn number<'de, V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let node = match self.range {
            Some((src, start, end)) => rv::rv__key_number(src.clone(), start, end, true)?,
            None => rv::rv__tree_key_number(self.name.into_owned())?,
        };
        let value = match node.p_value.p_node {
            Node::v_Unsigned(v) => visitor.visit_u64(v),
            Node::v_Negative(v) => visitor.visit_i64(v),
            Node::v_Real(v) => visitor.visit_f64(v),
            _ => unreachable!("numeric object key"),
        };
        let accepted = value.map_err(|mut error: Error| {
            error.at = Some(node.p_end);
            error
        })?;
        if let Some(issue) = node.p_trailing {
            return Err(issue.into());
        }
        Ok(accepted)
    }
}

macro_rules! numeric_keys {
    ($($method:ident),*) => {$(
        fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            self.number(visitor)
        }
    )*};
}

impl<'de> Deserializer<'de> for Field<'_> {
    type Error = Error;
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self.name {
            std::borrow::Cow::Owned(name) => visitor.visit_string(name),
            std::borrow::Cow::Borrowed(name) => visitor.visit_str(name),
        }
    }
    numeric_keys!(
        deserialize_i8,
        deserialize_i16,
        deserialize_i32,
        deserialize_i64,
        deserialize_u8,
        deserialize_u16,
        deserialize_u32,
        deserialize_u64,
        deserialize_i128,
        deserialize_u128,
        deserialize_f32,
        deserialize_f64
    );

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let flag = match self.range {
            Some((src, first, _)) => rv::rv__key_flag(src.clone(), first)?,
            None => rv::rv__tree_key_flag(self.name.to_string()),
        };
        match flag {
            Some(value) => visitor.visit_bool(value),
            None => Err(de::Error::invalid_type(
                de::Unexpected::Str(&self.name),
                &visitor,
            )),
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_enum(de::value::StrDeserializer::<Error>::new(&self.name))
    }

    serde::forward_to_deserialize_any! {
        char str string bytes byte_buf unit unit_struct seq tuple tuple_struct
        map struct identifier ignored_any
    }
}

impl<'a> Field<'a> {
    pub(super) fn borrowed(name: &'a str) -> Self {
        Self {
            name: name.into(),
            range: None,
        }
    }
}

impl<'de> de::IntoDeserializer<'de, Error> for Field<'_> {
    type Deserializer = Self;
    fn into_deserializer(self) -> Self {
        self
    }
}
