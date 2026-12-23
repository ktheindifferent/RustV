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
    syntax::rv_pointer_text(syntax::RvList::from_shared(parts.into_shared()))
}

pub async fn rv_pointer_parts(pointer: String) -> Result<super::RvList<String>, String> {
    syntax::rv_pointer_parts(pointer).map(|parts| super::RvList::from_shared(parts.into_shared()))
}

pub async fn rv_decode_at<T: serde::de::DeserializeOwned>(
    value: Value,
    pointer: String,
) -> Result<T, String> {
    let (item, path, _) = model::rv__locate(value, pointer, false)?;
    read_value(serde_json::Value::from(item), &path)
}
