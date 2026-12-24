// SPDX-License-Identifier: GPL-3.0-only
// Bridge RustV's ordered record values to the compiler's current record
// derives. Parsing, scalar classification and formatting belong to the caller.
use super::rv__Record as Value;
use serde::de::{
    self,
    value::{Error, MapDeserializer, SeqDeserializer},
    DeserializeOwned, IntoDeserializer, Visitor,
};

pub(super) async fn rv_deserialized<T: DeserializeOwned>(value: Value) -> Result<T, String> {
    #[cfg(not(target_family = "wasm"))]
    {
        crate::json::read_record(value)
    }
    #[cfg(target_family = "wasm")]
    {
        // Only the dynamic value is exposed in the browser playground.
        T::deserialize(value).map_err(|error| error.to_string())
    }
}

struct Key(String);

macro_rules! key_number {
    ($($method:ident $visit:ident),*) => {$(
        fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            match self.0.parse() {
                Ok(n) => visitor.$visit(n),
                Err(_) => visitor.visit_string(self.0),
            }
        }
    )*}
}

// Records keep field names as text. A typed map may ask for a numeric key.
impl<'de> de::Deserializer<'de> for Key {
    type Error = Error;
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_string(self.0)
    }
    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_enum(self.0.into_deserializer())
    }
    key_number!(
        deserialize_bool visit_bool,
        deserialize_i8 visit_i8, deserialize_i16 visit_i16,
        deserialize_i32 visit_i32, deserialize_i64 visit_i64,
        deserialize_u8 visit_u8, deserialize_u16 visit_u16,
        deserialize_u32 visit_u32, deserialize_u64 visit_u64,
        deserialize_f32 visit_f32, deserialize_f64 visit_f64
    );
    serde::forward_to_deserialize_any! {
        char str string bytes byte_buf option unit unit_struct newtype_struct
        seq tuple tuple_struct map struct identifier ignored_any
    }
}

impl<'de> IntoDeserializer<'de, Error> for Key {
    type Deserializer = Self;
    fn into_deserializer(self) -> Self {
        self
    }
}
impl<'de> IntoDeserializer<'de, Error> for Value {
    type Deserializer = Self;
    fn into_deserializer(self) -> Self {
        self
    }
}
impl<'de> de::Deserializer<'de> for Value {
    type Error = Error;
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self {
            Self::v_Absent => visitor.visit_none(),
            Self::v_Unit => visitor.visit_unit(),
            Self::v_Flag(v) => visitor.visit_bool(v),
            Self::v_Unsigned(v) => visitor.visit_u64(v),
            Self::v_Signed(v) => visitor.visit_i64(v),
            Self::v_Single(v) => visitor.visit_f32(v),
            Self::v_Real(v) => visitor.visit_f64(v),
            Self::v_String(v) => visitor.visit_string(v),
            Self::v_Array(items) => {
                SeqDeserializer::new(items.into_vec().into_iter()).deserialize_any(visitor)
            }
            Self::v_Table(fields) => {
                let entries = fields
                    .into_vec()
                    .into_iter()
                    .map(|(name, v)| (Key(name), v));
                MapDeserializer::new(entries).deserialize_any(visitor)
            }
        }
    }
    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if matches!(self, Self::v_Absent) {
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
        name: &'static str,
        names: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self {
            Self::v_String(variant) => visitor.visit_enum(variant.into_deserializer()),
            Self::v_Table(fields) if fields.as_slice().len() == 1 => {
                let map = MapDeserializer::new(fields.into_vec().into_iter());
                de::value::MapAccessDeserializer::new(map).deserialize_enum(name, names, visitor)
            }
            _ => self.deserialize_any(visitor),
        }
    }
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes byte_buf
        unit unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

use serde::ser::{self, Error as _, Serialize};

pub(super) async fn rv_serialized<T: Serialize>(value: T) -> Result<Value, String> {
    value.serialize(Capture).map_err(|error| error.to_string())
}

struct Capture;
struct Sequence(Option<&'static str>, Vec<Value>);
struct Fields {
    variant: Option<&'static str>,
    fields: Vec<(String, Value)>,
    key: Option<String>,
}

fn wrap(name: Option<&str>, value: Value) -> Value {
    match name {
        Some(name) => Value::v_Table(super::RvList::from_vec(vec![(name.to_owned(), value)])),
        None => value,
    }
}

macro_rules! scalar {
    ($($method:ident $ty:ty => $variant:ident),*) => {$(
        fn $method(self, v: $ty) -> Result<Value, Error> {
            Ok(Value::$variant(v.into()))
        }
    )*}
}

impl ser::Serializer for Capture {
    type Ok = Value;
    type Error = Error;
    type SerializeSeq = Sequence;
    type SerializeTuple = Sequence;
    type SerializeTupleStruct = Sequence;
    type SerializeTupleVariant = Sequence;
    type SerializeMap = Fields;
    type SerializeStruct = Fields;
    type SerializeStructVariant = Fields;

    scalar!(
        serialize_bool bool => v_Flag,
        serialize_i8 i8 => v_Signed, serialize_i16 i16 => v_Signed,
        serialize_i32 i32 => v_Signed, serialize_i64 i64 => v_Signed,
        serialize_u8 u8 => v_Unsigned, serialize_u16 u16 => v_Unsigned,
        serialize_u32 u32 => v_Unsigned, serialize_u64 u64 => v_Unsigned,
        serialize_f32 f32 => v_Single, serialize_f64 f64 => v_Real,
        serialize_char char => v_String, serialize_str &str => v_String
    );
    fn serialize_bytes(self, bytes: &[u8]) -> Result<Value, Error> {
        self.collect_seq(bytes)
    }
    fn serialize_none(self) -> Result<Value, Error> {
        Ok(Value::v_Absent)
    }
    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Value, Error> {
        value.serialize(self)
    }
    fn serialize_unit(self) -> Result<Value, Error> {
        Ok(Value::v_Unit)
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<Value, Error> {
        self.serialize_unit()
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
    ) -> Result<Value, Error> {
        self.serialize_str(name)
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<Value, Error> {
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        value: &T,
    ) -> Result<Value, Error> {
        Ok(wrap(Some(name), value.serialize(self)?))
    }
    fn serialize_seq(self, n: Option<usize>) -> Result<Sequence, Error> {
        Ok(Sequence(None, Vec::with_capacity(n.unwrap_or(0).min(4096))))
    }
    fn serialize_tuple(self, n: usize) -> Result<Sequence, Error> {
        self.serialize_seq(Some(n))
    }
    fn serialize_tuple_struct(self, _: &'static str, n: usize) -> Result<Sequence, Error> {
        self.serialize_tuple(n)
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        n: usize,
    ) -> Result<Sequence, Error> {
        let mut items = self.serialize_tuple(n)?;
        items.0 = Some(name);
        Ok(items)
    }
    fn serialize_map(self, n: Option<usize>) -> Result<Fields, Error> {
        Ok(Fields {
            variant: None,
            fields: Vec::with_capacity(n.unwrap_or(0).min(4096)),
            key: None,
        })
    }
    fn serialize_struct(self, _: &'static str, n: usize) -> Result<Fields, Error> {
        self.serialize_map(Some(n))
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        n: usize,
    ) -> Result<Fields, Error> {
        let mut fields = self.serialize_map(Some(n))?;
        fields.variant = Some(name);
        Ok(fields)
    }
}

macro_rules! sequence {
    ($kind:ident, $push:ident) => {
        impl ser::$kind for Sequence {
            type Ok = Value;
            type Error = Error;
            fn $push<T: Serialize + ?Sized>(&mut self, item: &T) -> Result<(), Error> {
                self.1.push(item.serialize(Capture)?);
                Ok(())
            }
            fn end(self) -> Result<Value, Error> {
                Ok(wrap(
                    self.0,
                    Value::v_Array(super::RvList::from_vec(self.1)),
                ))
            }
        }
    };
}
sequence!(SerializeSeq, serialize_element);
sequence!(SerializeTuple, serialize_element);
sequence!(SerializeTupleStruct, serialize_field);
sequence!(SerializeTupleVariant, serialize_field);

impl ser::SerializeMap for Fields {
    type Ok = Value;
    type Error = Error;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Error> {
        self.key = Some(match key.serialize(Capture)? {
            Value::v_String(v) => v,
            Value::v_Unsigned(v) => v.to_string(),
            Value::v_Signed(v) => v.to_string(),
            Value::v_Flag(v) => v.to_string(),
            _ => return Err(Error::custom("unsupported record key")),
        });
        Ok(())
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        let key = self
            .key
            .take()
            .ok_or_else(|| Error::custom("missing record key"))?;
        self.fields.push((key, value.serialize(Capture)?));
        Ok(())
    }
    fn end(self) -> Result<Value, Error> {
        Ok(wrap(
            self.variant,
            Value::v_Table(super::RvList::from_vec(self.fields)),
        ))
    }
}

macro_rules! record {
    ($kind:ident) => {
        impl ser::$kind for Fields {
            type Ok = Value;
            type Error = Error;
            fn serialize_field<T: Serialize + ?Sized>(
                &mut self,
                key: &'static str,
                value: &T,
            ) -> Result<(), Error> {
                self.fields
                    .push((key.to_owned(), value.serialize(Capture)?));
                Ok(())
            }
            fn end(self) -> Result<Value, Error> {
                ser::SerializeMap::end(self)
            }
        }
    };
}
record!(SerializeStruct);
record!(SerializeStructVariant);
