// SPDX-License-Identifier: GPL-3.0-only
//! Adapt Serde's callbacks to the field and index events used by core/json/json_path.rv.
//! Pass the original deserializer and errors through unchanged. Only a failing
//! read collects events. In particular, the location belongs to the decoder.
use serde::de::{
    Deserialize, DeserializeSeed, Deserializer, EnumAccess, Error, MapAccess, SeqAccess,
    VariantAccess, Visitor,
};
use std::borrow::Cow;
use std::fmt;

pub(super) type Events = Vec<(Option<String>, u64)>;
type Key<'de> = Option<Cow<'de, str>>;

pub(super) fn read<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    input: D,
) -> Result<T, (D::Error, Events)> {
    let mut events = Vec::new();
    T::deserialize(Tap::value(input, &mut events)).map_err(|e| (e, events))
}

// The same adapter follows a seed into its deserializer and visitor.
// While reading a map key, borrow its spelling when the input permits.
struct Tap<'a, 'de, T> {
    inner: T,
    events: &'a mut Events,
    key: Option<&'a mut Key<'de>>,
}

impl<'a, 'de, T> Tap<'a, 'de, T> {
    fn value(inner: T, events: &'a mut Events) -> Self {
        Self {
            inner,
            events,
            key: None,
        }
    }

    fn key(inner: T, events: &'a mut Events, key: &'a mut Key<'de>) -> Self {
        Self {
            inner,
            events,
            key: Some(key),
        }
    }
}

impl<'de, S: DeserializeSeed<'de>> DeserializeSeed<'de> for Tap<'_, 'de, S> {
    type Value = S::Value;
    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<S::Value, D::Error> {
        self.inner.deserialize(Tap {
            inner: input,
            events: self.events,
            key: self.key,
        })
    }
}

// Forward the precise request. Using deserialize_any here would change
// numeric conversion, ignored fields and the treatment of typed records.
macro_rules! inputs {
    ($($name:ident $(($($arg:ident: $ty:ty),*))?;)*) => {$(
        fn $name<V: Visitor<'de>>(self, $($($arg: $ty,)*)? visitor: V) -> Result<V::Value, D::Error> {
            self.inner.$name($($($arg,)*)? Tap { inner: visitor, events: self.events, key: self.key })
        }
    )*};
}

impl<'de, D: Deserializer<'de>> Deserializer<'de> for Tap<'_, 'de, D> {
    type Error = D::Error;
    inputs! {
        deserialize_any; deserialize_bool; deserialize_char;
        deserialize_i8; deserialize_i16; deserialize_i32; deserialize_i64; deserialize_i128;
        deserialize_u8; deserialize_u16; deserialize_u32; deserialize_u64; deserialize_u128;
        deserialize_f32; deserialize_f64;
        deserialize_str; deserialize_string; deserialize_bytes; deserialize_byte_buf;
        deserialize_option; deserialize_unit; deserialize_seq; deserialize_map;
        deserialize_identifier; deserialize_ignored_any;
        deserialize_unit_struct(name: &'static str);
        deserialize_newtype_struct(name: &'static str);
        deserialize_tuple(len: usize);
        deserialize_tuple_struct(name: &'static str, len: usize);
        deserialize_struct(name: &'static str, fields: &'static [&'static str]);
        deserialize_enum(name: &'static str, variants: &'static [&'static str]);
    }
    fn is_human_readable(&self) -> bool {
        self.inner.is_human_readable()
    }
}

macro_rules! scalars {
    ($($name:ident: $ty:ty;)*) => {$(
        fn $name<E: Error>(self, value: $ty) -> Result<V::Value, E> {
            if let Some(key) = self.key {
                *key = Some(Cow::Owned(value.to_string()));
            }
            self.inner.$name(value)
        }
    )*};
}

impl<'de, V: Visitor<'de>> Visitor<'de> for Tap<'_, 'de, V> {
    type Value = V::Value;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.expecting(f)
    }
    scalars! {
        visit_bool: bool; visit_char: char;
        visit_i8: i8; visit_i16: i16; visit_i32: i32; visit_i64: i64; visit_i128: i128;
        visit_u8: u8; visit_u16: u16; visit_u32: u32; visit_u64: u64; visit_u128: u128;
        visit_str: &str; visit_string: String;
    }

    fn visit_borrowed_str<E: Error>(self, value: &'de str) -> Result<V::Value, E> {
        if let Some(key) = self.key {
            *key = Some(Cow::Borrowed(value));
        }
        self.inner.visit_borrowed_str(value)
    }
    fn visit_f32<E: Error>(self, value: f32) -> Result<V::Value, E> {
        self.inner.visit_f32(value)
    }
    fn visit_f64<E: Error>(self, value: f64) -> Result<V::Value, E> {
        self.inner.visit_f64(value)
    }
    fn visit_bytes<E: Error>(self, value: &[u8]) -> Result<V::Value, E> {
        self.inner.visit_bytes(value)
    }
    fn visit_borrowed_bytes<E: Error>(self, value: &'de [u8]) -> Result<V::Value, E> {
        self.inner.visit_borrowed_bytes(value)
    }
    fn visit_byte_buf<E: Error>(self, value: Vec<u8>) -> Result<V::Value, E> {
        self.inner.visit_byte_buf(value)
    }
    fn visit_none<E: Error>(self) -> Result<V::Value, E> {
        self.inner.visit_none()
    }
    fn visit_unit<E: Error>(self) -> Result<V::Value, E> {
        self.inner.visit_unit()
    }
    fn visit_some<D: Deserializer<'de>>(self, input: D) -> Result<V::Value, D::Error> {
        self.inner.visit_some(Tap {
            inner: input,
            events: self.events,
            key: self.key,
        })
    }
    fn visit_newtype_struct<D: Deserializer<'de>>(self, input: D) -> Result<V::Value, D::Error> {
        self.inner.visit_newtype_struct(Tap {
            inner: input,
            events: self.events,
            key: self.key,
        })
    }
    fn visit_seq<A: SeqAccess<'de>>(self, inner: A) -> Result<V::Value, A::Error> {
        self.inner.visit_seq(Items {
            inner,
            events: self.events,
            index: 0,
        })
    }
    fn visit_map<A: MapAccess<'de>>(self, inner: A) -> Result<V::Value, A::Error> {
        self.inner.visit_map(Fields {
            inner,
            events: self.events,
            key: None,
        })
    }
    fn visit_enum<A: EnumAccess<'de>>(self, inner: A) -> Result<V::Value, A::Error> {
        self.inner.visit_enum(Tap {
            inner,
            events: self.events,
            key: self.key,
        })
    }
}

// Missing separators fail in the parent before a child seed is
// entered. Only report an index or key if decoding its value began.
struct Child<'a, S, F>(S, &'a mut Events, F);

impl<'de, S, F> DeserializeSeed<'de> for Child<'_, S, F>
where
    S: DeserializeSeed<'de>,
    F: FnOnce(&mut Events),
{
    type Value = S::Value;
    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<S::Value, D::Error> {
        let Self(seed, events, failed) = self;
        seed.deserialize(Tap::value(input, events))
            .inspect_err(|_| failed(events))
    }
}

struct Items<'a, A> {
    inner: A,
    events: &'a mut Events,
    index: u64,
}

impl<'de, A: SeqAccess<'de>> SeqAccess<'de> for Items<'_, A> {
    type Error = A::Error;
    fn next_element_seed<S: DeserializeSeed<'de>>(
        &mut self,
        seed: S,
    ) -> Result<Option<S::Value>, A::Error> {
        let index = self.index;
        self.index += 1;
        self.inner
            .next_element_seed(Child(seed, self.events, |events: &mut Events| {
                events.push((None, index));
            }))
    }
    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint()
    }
}

struct Fields<'a, 'de, A> {
    inner: A,
    events: &'a mut Events,
    key: Key<'de>,
}

fn field(events: &mut Events, key: Key<'_>) {
    if let Some(name) = key {
        events.push((Some(name.into_owned()), 0));
    }
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for Fields<'_, 'de, A> {
    type Error = A::Error;
    fn next_key_seed<S: DeserializeSeed<'de>>(
        &mut self,
        seed: S,
    ) -> Result<Option<S::Value>, A::Error> {
        self.key = None;
        self.inner
            .next_key_seed(Tap::key(seed, self.events, &mut self.key))
            .inspect_err(|_| field(self.events, self.key.take()))
    }
    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, A::Error> {
        let key = self.key.take();
        self.inner
            .next_value_seed(Child(seed, self.events, |events: &mut Events| {
                field(events, key)
            }))
    }
    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint()
    }
}

impl<'a, 'de, A: EnumAccess<'de>> EnumAccess<'de> for Tap<'a, 'de, A> {
    type Error = A::Error;
    type Variant = Fields<'a, 'de, A::Variant>;
    fn variant_seed<S: DeserializeSeed<'de>>(
        self,
        seed: S,
    ) -> Result<(S::Value, Self::Variant), A::Error> {
        let mut key = None;
        let (value, inner) = self
            .inner
            .variant_seed(Tap::key(seed, self.events, &mut key))?;
        if let Some(name) = self.key {
            *name = key.take();
        }
        Ok((
            value,
            Fields {
                inner,
                events: self.events,
                key,
            },
        ))
    }
}

impl<'de, A: VariantAccess<'de>> VariantAccess<'de> for Fields<'_, 'de, A> {
    type Error = A::Error;
    fn unit_variant(self) -> Result<(), A::Error> {
        self.inner
            .unit_variant()
            .inspect_err(|_| field(self.events, self.key))
    }
    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<S::Value, A::Error> {
        self.inner
            .newtype_variant_seed(Tap::value(seed, self.events))
            .inspect_err(|_| field(self.events, self.key))
    }
    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, A::Error> {
        self.inner
            .tuple_variant(len, Tap::value(visitor, self.events))
            .inspect_err(|_| field(self.events, self.key))
    }
    fn struct_variant<V: Visitor<'de>>(
        self,
        names: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, A::Error> {
        self.inner
            .struct_variant(names, Tap::value(visitor, self.events))
            .inspect_err(|_| field(self.events, self.key))
    }
}
