// SPDX-License-Identifier: GPL-3.0-only
//! Adapt the RustV scanner to the interpreter's typed JSON wire format.
//! Keep duplicate names in order until the destination type is known.
use super::{Reply, MAX_ITEMS, MAX_TEXT};
use crate::json_scan::rustv::{self as rv, rv__Node as Node};
use serde_json::{json, Value};

pub(super) fn tree(item: &rv::rv_Value) -> Value {
    match &item.p_node {
        Node::v_Null => Value::Null,
        Node::v_Flag(flag) => Value::Bool(*flag),
        Node::v_String(text) => Value::String(text.clone()),
        Node::v_Unsigned(n) => json!({"integer": n.to_string()}),
        Node::v_Negative(n) => json!({"integer": n.to_string()}),
        Node::v_Real(n) => json!({"real": n}),
        Node::v_Array(items) => Value::Array(items.as_slice().iter().map(tree).collect()),
        Node::v_Object(fields) => {
            let entries = fields
                .as_map()
                .iter()
                .map(|(k, v)| Value::Array(vec![Value::String(k.clone()), tree(v)]))
                .collect();
            object(entries)
        }
    }
}

fn object(entries: Vec<Value>) -> Value {
    Value::Object(serde_json::Map::from_iter([(
        "fields".to_owned(),
        Value::Array(entries),
    )]))
}

pub(super) fn decode(text: &str) -> Reply {
    if text.len() > MAX_TEXT {
        return Err("JSON exceeds the playground text limit".into());
    }
    let src = rv::rv__source(text.to_owned());
    let start = rv::rv__skip(src.clone(), 0);
    let mut left = MAX_ITEMS;
    let (end, value) = read(&src, start, 0, &mut left)?;
    rv::rv__complete(src, end)?;
    Ok(value)
}

fn read(
    src: &rv::rv__Source,
    start: u64,
    depth: u64,
    left: &mut usize,
) -> Result<(u64, Value), String> {
    let ch = rv::rv__typed_kind(src.clone(), start);
    if ch != b'[' as u64 && ch != b'{' as u64 {
        let (end, item) = rv::rv__typed_item(src.clone(), start)?;
        let mut wire = tree(&item);
        // An f32 reader needs the original digits, including any beyond
        // the nearest binary64 halfway point. Integers already have them.
        if let Node::v_Real(_) = item.p_node {
            let digits = src
                .p_data
                .get(start as usize..end as usize)
                .and_then(|data| std::str::from_utf8(data).ok())
                .ok_or("invalid JSON number")?;
            wire["digits"] = Value::String(digits.to_owned());
        }
        return Ok((end, wire));
    }
    let close = ch + 2;
    let mut at = rv::rv__typed_open(src.clone(), start, depth, close)?;
    let mut entries = Vec::new();
    loop {
        let (next, more) = rv::rv__typed_next(src.clone(), at, close, entries.is_empty())?;
        if !more {
            let end = rv::rv__typed_close(src.clone(), next, close)?;
            let value = if ch == b'[' as u64 {
                Value::Array(entries)
            } else {
                object(entries)
            };
            return Ok((end, value));
        }
        *left = left
            .checked_sub(1)
            .ok_or("too many JSON elements for the playground")?;
        if ch == b'[' as u64 {
            let (end, item) = read(src, next, depth + 1, left)?;
            entries.push(item);
            at = end;
        } else {
            let (colon, key) = rv::rv__typed_key(src.clone(), next)?;
            let value = rv::rv__typed_colon(src.clone(), colon)?;
            let (end, item) = read(src, value, depth + 1, left)?;
            // Escapes take more bytes than their decoded UTF-8 text. A
            // direct numeric or boolean map key must use literal digits
            // or letters. Text keys and record names still use the text.
            let escaped = colon - next != key.len() as u64 + 2;
            let mut pair = vec![Value::String(key), item];
            if escaped {
                pair.push(Value::Bool(true));
            }
            entries.push(Value::Array(pair));
            at = end;
        }
    }
}
