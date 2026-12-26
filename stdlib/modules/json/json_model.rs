// SPDX-License-Identifier: GPL-3.0-only
// JSON values live in the shared scanner. The current Rust record derives
// exchange them with Serde through this module.
use crate::json_scan::rustv::{self as model, rv__Node as Node};
use serde::{Deserialize, Serialize};

pub type Value = model::rv_Value;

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

impl Default for Value {
    fn default() -> Self {
        model::rv_Value(Node::v_Null)
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (text, _) = model::rv__json_text(self.clone(), u64::MAX, true, out.alternate())
            .ok_or(std::fmt::Error)?;
        out.write_str(&text)
    }
}

impl std::fmt::Debug for Value {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Keep the familiar host diagnostic representation while walking
        // borrowed fields directly. The browser needs no foreign JSON tree.
        use std::fmt::Debug;
        match &self.p_node {
            Node::v_Null => out.write_str("Null"),
            Node::v_Flag(flag) => write!(out, "Bool({flag})"),
            Node::v_String(value) => write!(out, "String({value:?})"),
            Node::v_Negative(n) => write!(out, "Number({n})"),
            Node::v_Unsigned(n) => write!(out, "Number({n})"),
            Node::v_Real(n) if n.is_finite() => {
                write!(out, "Number({})", model::rv__number(n.to_bits(), false))
            }
            Node::v_Real(_) => out.write_str("Null"),
            Node::v_Array(items) => {
                out.write_str("Array ")?;
                Debug::fmt(items.as_slice(), out)
            }
            Node::v_Object(fields) => {
                out.write_str("Object ")?;
                Debug::fmt(fields.as_map(), out)
            }
        }
    }
}

// The compiler can borrow a local, field or indexed value directly.
// Keep the signatures shared by bootstrap/reads.rs and compiler/reads.rv.
impl Value {
    pub fn is_null(&self) -> bool {
        matches!(self.p_node, Node::v_Null)
    }

    pub fn is_i64(&self) -> bool {
        model::rv_is_i64(self.clone())
    }

    pub fn as_bool(&self) -> Option<bool> {
        if let Node::v_Flag(b) = self.p_node {
            Some(b)
        } else {
            None
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        if let Node::v_Unsigned(n) = self.p_node {
            Some(n)
        } else {
            None
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self.p_node {
            Node::v_Unsigned(_) | Node::v_Negative(_) | Node::v_Real(_) => {
                model::rv_real(self.clone())
            }
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        if let Node::v_String(s) = &self.p_node {
            Some(s)
        } else {
            None
        }
    }

    pub fn as_array(&self) -> Option<&[Self]> {
        match &self.p_node {
            Node::v_Array(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&std::collections::BTreeMap<String, Self>> {
        match &self.p_node {
            Node::v_Object(fields) => Some(fields.as_map()),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&Self> {
        if let Node::v_Object(fields) = &self.p_node {
            fields.as_map().get(key)
        } else {
            None
        }
    }

    pub fn pointer(&self, pointer: &str) -> Option<&Self> {
        let mut current = self;
        for key in model::rv_pointer_parts(pointer.to_owned()).ok()?.into_vec() {
            current = match &current.p_node {
                Node::v_Array(items) => items
                    .as_slice()
                    .get(usize::try_from(model::rv__index(key)?).ok()?)?,
                _ => current.get(&key)?,
            };
        }
        Some(current)
    }
}

pub async fn rv_parse(text: String) -> Result<Value, String> {
    model::rv_parse(text)
}

pub async fn rv_parse_bytes(bytes: std::sync::Arc<[u8]>) -> Result<Value, String> {
    model::rv_parse_bytes(bytes)
}

pub async fn rv_is_null(value: Value) -> bool {
    model::rv_is_null(value)
}
pub async fn rv_is_i64(value: Value) -> bool {
    model::rv_is_i64(value)
}
pub async fn rv_real(value: Value) -> Option<f64> {
    model::rv_real(value)
}
pub async fn rv_int(value: Value) -> Option<u64> {
    model::rv_int(value)
}
pub async fn rv_bool(value: Value) -> Option<bool> {
    model::rv_bool(value)
}
pub async fn rv_text(value: Value) -> Option<String> {
    model::rv_text(value)
}
pub async fn rv_get(value: Value, key: String) -> Option<Value> {
    model::rv_get(value, key)
}
pub async fn rv_at(value: Value, index: u64) -> Option<Value> {
    model::rv_at(value, index)
}
pub async fn rv_array(value: Value) -> Result<super::RvList<Value>, String> {
    model::rv_array(value).map(|items| super::RvList::from_shared(items.into_shared()))
}
pub async fn rv_keys(value: Value) -> Option<super::RvList<String>> {
    model::rv_keys(value).map(|names| super::RvList::from_shared(names.into_shared()))
}
pub async fn rv_with_field(object: Value, key: String, value: Value) -> Result<Value, String> {
    model::rv_with_field(object, key, value)
}
pub async fn rv_pointer(value: Value, pointer: String) -> Option<Value> {
    model::rv_pointer(value, pointer)
}
pub async fn rv_replace_at(
    value: Value,
    pointer: String,
    replacement: Value,
) -> Result<Value, String> {
    model::rv_replace_at(value, pointer, replacement)
}
pub async fn rv_remove_at(value: Value, pointer: String) -> Result<Value, String> {
    model::rv_remove_at(value, pointer)
}
pub async fn rv_redact_keys(
    value: Value,
    fragments: super::RvList<String>,
    segments: super::RvList<String>,
) -> Value {
    model::rv_redact_keys(
        value,
        model::RvList::from_shared(fragments.into_shared()),
        model::RvList::from_shared(segments.into_shared()),
    )
}
// SQLite exposes row identifiers as JSON integers and accepts scalar
// parameters. Keep the signed range distinct from floating-point values.
impl From<i64> for Value {
    fn from(number: i64) -> Self {
        model::rv_Value(if number < 0 {
            Node::v_Negative(number)
        } else {
            Node::v_Unsigned(number as u64)
        })
    }
}

impl Value {
    pub fn is_f64(&self) -> bool {
        matches!(self.p_node, Node::v_Real(_))
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self.p_node {
            Node::v_Unsigned(n) => n.try_into().ok(),
            Node::v_Negative(n) => Some(n),
            _ => None,
        }
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        model::rv_Value(Node::v_String(text))
    }
}

impl From<std::collections::BTreeMap<String, Value>> for Value {
    fn from(fields: std::collections::BTreeMap<String, Value>) -> Self {
        model::rv_Value(Node::v_Object(model::RvMap::from(fields)))
    }
}

impl TryFrom<f64> for Value {
    type Error = &'static str;

    fn try_from(n: f64) -> Result<Self, Self::Error> {
        if n.is_finite() {
            Ok(model::rv_Value(Node::v_Real(n)))
        } else {
            Err("expected a finite JSON number")
        }
    }
}

impl Value {
    /// Return the compact UTF-8 length, or None as soon as a token exceeds the budget.
    pub fn compact_len(&self, limit: u64) -> Option<u64> {
        model::rv__json_text(self.clone(), limit, false, false).map(|(_, size)| size)
    }
}

pub async fn rv_encode(value: Value) -> String {
    model::rv_encode(value)
}
