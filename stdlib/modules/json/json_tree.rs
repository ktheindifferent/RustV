// SPDX-License-Identifier: GPL-3.0-only
//! Borrow a RustV value for one Serde visit. A second JSON tree would
//! copy every field, including the ones a record ignores.
use super::input::{Error, Field};
use super::{Node, Value};
use serde::de::{
    self,
    value::{MapDeserializer, SeqDeserializer, StrDeserializer},
    DeserializeSeed, Deserializer, EnumAccess, IntoDeserializer, VariantAccess, Visitor,
};

pub(super) struct Tree<'a>(pub(super) &'a Value);

impl Tree<'_> {
    fn mismatch(&self, expected: &'static str) -> Error {
        let kind = match &self.0.p_node {
            Node::v_Null => de::Unexpected::Unit,
            Node::v_Flag(v) => de::Unexpected::Bool(*v),
            Node::v_Unsigned(v) => de::Unexpected::Unsigned(*v),
            Node::v_Negative(v) => de::Unexpected::Signed(*v),
            Node::v_Real(v) => de::Unexpected::Float(*v),
            Node::v_String(v) => de::Unexpected::Str(v),
            Node::v_Array(_) => de::Unexpected::Seq,
            Node::v_Object(_) => de::Unexpected::Map,
        };
        de::Error::invalid_type(kind, &expected)
    }
}

impl<'de> IntoDeserializer<'de, Error> for Tree<'_> {
    type Deserializer = Self;
    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for Tree<'_> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match &self.0.p_node {
            Node::v_Null => visitor.visit_unit(),
            Node::v_Flag(v) => visitor.visit_bool(*v),
            Node::v_Unsigned(v) => visitor.visit_u64(*v),
            Node::v_Negative(v) => visitor.visit_i64(*v),
            Node::v_Real(v) => visitor.visit_f64(*v),
            Node::v_String(v) => visitor.visit_str(v),
            Node::v_Array(values) => {
                let mut items = values.as_slice().iter().map(Tree);
                let result = visitor.visit_seq(SeqDeserializer::new(&mut items))?;
                if items.len() != 0 {
                    return Err(de::Error::invalid_length(
                        values.as_slice().len(),
                        &"fewer elements in array",
                    ));
                }
                Ok(result)
            }
            Node::v_Object(fields) => {
                let items = fields
                    .as_map()
                    .iter()
                    .map(|(key, value)| (Field::borrowed(key), Tree(value)));
                MapDeserializer::new(items).deserialize_any(visitor)
            }
        }
    }

    fn deserialize_f32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if let Node::v_Real(value) = &self.0.p_node {
            let number =
                super::model::rv__json_narrow(*value).map_err(<Error as de::Error>::custom)?;
            visitor.visit_f32(number)
        } else {
            self.deserialize_any(visitor)
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if matches!(self.0.p_node, Node::v_Null) {
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_unit()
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
        match &self.0.p_node {
            Node::v_String(s) => visitor.visit_enum(StrDeserializer::new(s)),
            Node::v_Object(fields) if fields.as_map().len() == 1 => {
                let (key, item) = fields.as_map().first_key_value().unwrap();
                visitor.visit_enum(Variant(key, Tree(item)))
            }
            Node::v_Object(_) => Err(de::Error::invalid_type(
                de::Unexpected::Map,
                &"map with a single key",
            )),
            _ => Err(self.mismatch("string or map")),
        }
    }

    serde::forward_to_deserialize_any! {
        bool char i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f64
        str string bytes byte_buf unit unit_struct seq tuple tuple_struct
        map struct identifier
    }
}

struct Variant<'a>(&'a str, Tree<'a>);
impl<'a, 'de> EnumAccess<'de> for Variant<'a> {
    type Error = Error;
    type Variant = Tree<'a>;
    fn variant_seed<S: DeserializeSeed<'de>>(
        self,
        seed: S,
    ) -> Result<(S::Value, Self::Variant), Error> {
        Ok((
            seed.deserialize(StrDeserializer::<Error>::new(self.0))?,
            self.1,
        ))
    }
}

impl<'de> VariantAccess<'de> for Tree<'_> {
    type Error = Error;
    fn unit_variant(self) -> Result<(), Error> {
        de::Deserialize::deserialize(self)
    }
    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<S::Value, Error> {
        seed.deserialize(self)
    }
    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, Error> {
        let Node::v_Array(items) = &self.0.p_node else {
            return Err(self.mismatch("tuple variant"));
        };
        if items.as_slice().is_empty() {
            return visitor.visit_unit();
        }
        self.deserialize_tuple(len, visitor)
    }
    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        if !matches!(self.0.p_node, Node::v_Object(_)) {
            return Err(self.mismatch("struct variant"));
        }
        self.deserialize_struct("", fields, visitor)
    }
}
