// SPDX-License-Identifier: GPL-3.0-only
//! Serde entry points shared by the record readers emitted by RustV.
//! Keep the original visitor requests for non-JSON hosts and path tracking.
use serde::de::{self, Deserialize, DeserializeSeed, Deserializer, Error, Visitor};
use std::{fmt, marker::PhantomData};

#[derive(Clone, Copy)]
pub struct Field {
    pub names: &'static [&'static str],
    pub lookup: fn(&str) -> Option<usize>,
    pub count: usize,
    pub strict: bool,
}

impl<'de> DeserializeSeed<'de> for Field {
    type Value = Option<usize>;

    fn deserialize<D: Deserializer<'de>>(self, value: D) -> Result<Self::Value, D::Error> {
        value.deserialize_identifier(self)
    }
}

impl<'de> Visitor<'de> for Field {
    type Value = Option<usize>;

    fn expecting(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str("field identifier")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<Self::Value, E> {
        match (self.lookup)(name) {
            None if self.strict => Err(E::unknown_field(name, self.names)),
            index => Ok(index),
        }
    }

    fn visit_bytes<E: Error>(self, key: &[u8]) -> Result<Self::Value, E> {
        match std::str::from_utf8(key) {
            Ok(name) => self.visit_str(name),
            Err(_) if self.strict => {
                Err(E::unknown_field(&String::from_utf8_lossy(key), self.names))
            }
            Err(_) => Ok(None),
        }
    }

    fn visit_u64<E: Error>(self, index: u64) -> Result<Self::Value, E> {
        if index < self.count as u64 {
            Ok(Some(index as usize))
        } else if self.strict {
            let expected = format!("field index 0 <= i < {}", self.count);
            Err(E::invalid_value(
                de::Unexpected::Unsigned(index),
                &expected.as_str(),
            ))
        } else {
            Ok(None)
        }
    }
}

// The declared field can be T, with T instantiated as Option<U> by the
// caller. Let that type request an option when a named field was absent.
pub fn missing<'de, T: Deserialize<'de>, E: Error>(name: &'static str) -> Result<T, E> {
    T::deserialize(Absent(name, PhantomData))
}

struct Absent<E>(&'static str, PhantomData<E>);

impl<'de, E: Error> Deserializer<'de> for Absent<E> {
    type Error = E;

    fn deserialize_option<V: Visitor<'de>>(self, target: V) -> Result<V::Value, E> {
        target.visit_none()
    }

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, E> {
        Err(E::missing_field(self.0))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple tuple_struct
        map struct enum identifier ignored_any
    }
}
