// SPDX-License-Identifier: GPL-3.0-only
// Included by json.rs in native and compiled WebAssembly runtimes.

#[path = "json_input.rs"]
mod input;

fn typed<T: serde::de::DeserializeOwned>(
    value: &mut Option<T>,
    src: syntax::rv__Source,
    at: u64,
) -> syntax::rv__Read {
    let mut reader = input::Reader { src, at, depth: 0 };
    match events::read(&mut reader) {
        Ok(item) => {
            *value = Some(item);
            syntax::rv__Read(reader.at, None, false, syntax::RvList::new(Vec::new()))
        }
        Err((cause, events)) => syntax::rv__Read(
            cause.at.unwrap_or(reader.at),
            Some(cause.detail),
            cause.located,
            syntax::RvList::new(events),
        ),
    }
}

pub async fn rv_decode<T: serde::de::DeserializeOwned>(text: String) -> Result<T, String> {
    let mut item = None;
    syntax::rv_decode(text, |src, at| typed(&mut item, src, at))?;
    Ok(item.expect("successful JSON read"))
}

pub async fn rv_decode_bytes<T: serde::de::DeserializeOwned>(
    bytes: std::sync::Arc<[u8]>,
) -> Result<T, String> {
    let mut item = None;
    syntax::rv_decode_bytes(bytes, |src, at| typed(&mut item, src, at))?;
    Ok(item.expect("successful JSON read"))
}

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
