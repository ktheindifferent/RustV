// SPDX-License-Identifier: GPL-3.0-only
//! Keep the interpreter's positional calls and tagged replies on the SDK
//! JSON model. A missing optional argument has the same meaning as null.
use super::{ready, Reply, MAX_WIRE};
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

pub(super) fn reply<T: serde::Serialize>(data: T) -> Reply {
    ready(crate::json::message_value(data))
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

pub(super) fn encode<T: serde::Serialize>(out: &mut Vec<u8>, value: &T) {
    out.clear();
    if crate::json::write_message(&mut Buffer(out), value).is_err() {
        out.clear();
        out.extend_from_slice(br#"{"Err":"SDK result exceeds playground memory limit"}"#);
    }
}
