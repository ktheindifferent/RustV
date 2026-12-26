// SPDX-License-Identifier: GPL-3.0-only
// Keep native record conversions separate from dynamic JSON values.
use serde::{Deserialize, Serialize};

impl Serialize for Value {
    fn serialize<S: serde::Serializer>(&self, encoder: S) -> Result<S::Ok, S::Error> {
        match &self.p_node {
            Node::v_Null => encoder.serialize_unit(),
            Node::v_Flag(flag) => encoder.serialize_bool(*flag),
            Node::v_Unsigned(n) => encoder.serialize_u64(*n),
            Node::v_Negative(n) => encoder.serialize_i64(*n),
            Node::v_Real(n) => encoder.serialize_f64(*n),
            Node::v_String(s) => encoder.serialize_str(s),
            Node::v_Array(items) => items.as_slice().serialize(encoder),
            Node::v_Object(fields) => fields.as_map().serialize(encoder),
        }
    }
}

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_any(dynamic::Dynamic)
    }
}

// The playground also reads nested json.Value fields, without loading
// the typed tree deserializer from the full SDK.
mod dynamic {
    use super::{model, Node, Value};
    use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
    use std::fmt;

    pub(super) struct Dynamic;
    impl<'de> Visitor<'de> for Dynamic {
        type Value = Value;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a JSON value")
        }
        fn visit_unit<E>(self) -> Result<Value, E> {
            Ok(model::rv_Value(Node::v_Null))
        }
        fn visit_none<E: de::Error>(self) -> Result<Value, E> {
            self.visit_unit()
        }
        fn visit_some<D: Deserializer<'de>>(self, input: D) -> Result<Value, D::Error> {
            input.deserialize_any(self)
        }
        fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
            Ok(model::rv_Value(Node::v_Flag(v)))
        }
        fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
            Ok(model::rv_Value(if v < 0 {
                Node::v_Negative(v)
            } else {
                Node::v_Unsigned(v as u64)
            }))
        }
        fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
            Ok(model::rv_Value(Node::v_Unsigned(v)))
        }
        fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
            Ok(model::rv_Value(if v.is_finite() {
                Node::v_Real(v)
            } else {
                Node::v_Null
            }))
        }
        fn visit_str<E: de::Error>(self, text: &str) -> Result<Value, E> {
            self.visit_string(text.to_owned())
        }
        fn visit_string<E>(self, text: String) -> Result<Value, E> {
            Ok(model::rv_Value(Node::v_String(text)))
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
            let mut items = Vec::new();
            while let Some(item) = seq.next_element()? {
                items.push(item);
            }
            Ok(model::rv_Value(Node::v_Array(model::RvList::new(items))))
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
            let mut fields = std::collections::BTreeMap::new();
            while let Some((name, item)) = map.next_entry::<String, Value>()? {
                fields.insert(name, item);
            }
            Ok(model::rv_Value(Node::v_Object(model::RvMap::from(fields))))
        }
    }
}

#[cfg(all(not(target_family = "wasm"), any(feature = "full", feature = "portable-data")))]
impl From<serde_json::Value> for Value {
    fn from(value: serde_json::Value) -> Self {
        use serde_json::Value as Json;
        model::rv_Value(match value {
            Json::Null => Node::v_Null,
            Json::Bool(flag) => Node::v_Flag(flag),
            Json::Number(n) => {
                if let Some(i) = n.as_u64() {
                    Node::v_Unsigned(i)
                } else if let Some(i) = n.as_i64() {
                    Node::v_Negative(i)
                } else {
                    Node::v_Real(n.as_f64().expect("finite JSON number"))
                }
            }
            Json::String(text) => Node::v_String(text),
            Json::Array(items) => Node::v_Array(model::RvList::new(
                items.into_iter().map(Into::into).collect(),
            )),
            Json::Object(fields) => Node::v_Object(model::RvMap::from(
                fields
                    .into_iter()
                    .map(|(k, v)| (k, v.into()))
                    .collect::<std::collections::BTreeMap<_, _>>(),
            )),
        })
    }
}

#[cfg(all(not(target_family = "wasm"), any(feature = "full", feature = "portable-data")))]
impl From<Value> for serde_json::Value {
    fn from(value: Value) -> Self {
        match value.p_node {
            Node::v_Null => Self::Null,
            Node::v_Flag(flag) => Self::Bool(flag),
            Node::v_Unsigned(n) => n.into(),
            Node::v_Negative(n) => n.into(),
            Node::v_Real(n) => n.into(),
            Node::v_String(s) => Self::String(s),
            Node::v_Array(items) => {
                Self::Array(items.into_vec().into_iter().map(Into::into).collect())
            }
            Node::v_Object(fields) => Self::Object(
                fields
                    .into_map()
                    .into_iter()
                    .map(|(k, v)| (k, v.into()))
                    .collect(),
            ),
        }
    }
}
