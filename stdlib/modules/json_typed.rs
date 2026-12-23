// SPDX-License-Identifier: GPL-3.0-only
// Included by json.rs in the native and compiled WebAssembly runtimes.

fn read_value<'de, T, D>(input: D, path: &str) -> Result<T, String>
where
    T: serde::de::DeserializeOwned,
    D: serde::Deserializer<'de, Error = serde_json::Error>,
{
    events::read(input).map_err(|(cause, events)| {
        syntax::rv__diagnostic(
            path.to_owned(),
            syntax::RvList::new(events),
            cause.to_string(),
            cause.line() as u64,
            cause.column() as u64,
        )
    })
}

fn decode_json<T: serde::de::DeserializeOwned>(bytes: &[u8], path: &str) -> Result<T, String> {
    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    let value = read_value(&mut decoder, path)?;
    // Deserializing a single T on its own would silently accept trailing input.
    decoder.end().map_err(|error| format!("{path}: {error}"))?;
    Ok(value)
}

pub async fn rv_decode_bytes<T: serde::de::DeserializeOwned>(
    bytes: std::sync::Arc<[u8]>,
) -> Result<T, String> {
    decode_json(&bytes, "$")
}

pub async fn rv_pointer_text(parts: super::RvList<String>) -> String {
    syntax::rv_pointer_text(syntax::RvList::new(parts.into_vec()))
}

pub async fn rv_pointer_parts(pointer: String) -> Result<super::RvList<String>, String> {
    syntax::rv_pointer_parts(pointer).map(|parts| super::RvList::new(parts.into_vec()))
}

fn array_index(key: &str) -> Option<usize> {
    if key.starts_with('+') || (key.starts_with('0') && key.len() > 1) {
        return None;
    }
    key.parse().ok()
}

fn walk_json<'a>(mut value: &'a Value, parts: &[String]) -> Result<(&'a Value, String), String> {
    let mut path = "$".to_owned();
    for key in parts {
        if let Some(items) = value.as_array() {
            let index =
                array_index(key).ok_or_else(|| format!("{path}: expected an array index"))?;
            path.push_str(&format!("[{index}]"));
            value = items
                .get(index)
                .ok_or_else(|| format!("{path}: array index out of bounds"))?;
        } else {
            path.push_str(&syntax::rv__member(key.clone()));
            value = value
                .get(key)
                .ok_or_else(|| format!("{path}: missing JSON field"))?;
        }
    }
    Ok((value, path))
}

pub async fn rv_decode_at<T: serde::de::DeserializeOwned>(
    value: Value,
    pointer: String,
) -> Result<T, String> {
    let parts = syntax::rv_pointer_parts(pointer)?;
    let (item, path) = walk_json(&value, parts.as_slice())?;
    read_value(item, &path)
}

pub async fn rv_replace_at(
    mut value: Value,
    pointer: String,
    replacement: Value,
) -> Result<Value, String> {
    let parts = syntax::rv_pointer_parts(pointer.clone())?;
    walk_json(&value, parts.as_slice())?;
    *value.pointer_mut(&pointer).ok_or("missing JSON value")? = replacement;
    Ok(value)
}

pub async fn rv_remove_at(mut value: Value, pointer: String) -> Result<Value, String> {
    let parts = syntax::rv_pointer_parts(pointer.clone())?;
    walk_json(&value, parts.as_slice())?;
    let last = parts
        .as_slice()
        .last()
        .ok_or("cannot remove the JSON root")?;
    let (parent, _) = pointer
        .rsplit_once('/')
        .ok_or("expected a nonempty pointer")?;
    match value.pointer_mut(parent) {
        Some(Value::Object(fields)) => {
            fields.remove(last);
        }
        Some(Value::Array(items)) => {
            items.remove(array_index(last).ok_or("expected an array index")?);
        }
        _ => return Err("expected a JSON object or array".into()),
    }
    Ok(value)
}
