// SPDX-License-Identifier: GPL-3.0-only
// Included by json.rs in native and compiled WebAssembly runtimes.

#[path = "json_input.rs"]
mod input;
#[cfg(feature = "full")]
pub(crate) use input::read_pages;

fn typed<T: serde::de::DeserializeOwned>(
    value: &mut Option<T>,
    src: syntax::rv__Source,
    at: u64,
) -> syntax::rv__Read {
    let mut reader = input::Reader::new(src, at);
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
    read_bytes(bytes)
}

fn read_bytes<T: serde::de::DeserializeOwned>(bytes: std::sync::Arc<[u8]>) -> Result<T, String> {
    let mut item = None;
    syntax::rv_decode_bytes(bytes, |src, at| typed(&mut item, src, at))?;
    Ok(item.expect("successful JSON read"))
}

// The desktop recorder and the browser's frame loop are synchronous.
// Feed their typed records through the same RustV reader and writer as
// ordinary SDK calls without running an executor inside a callback.
#[doc(hidden)]
pub fn read_message<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    read_bytes(std::sync::Arc::from(bytes))
}

#[path = "json_output.rs"]
mod output;

#[doc(hidden)]
pub fn write_message<T: serde::Serialize>(
    target: &mut dyn std::io::Write,
    value: &T,
) -> Result<(), String> {
    output::write(target, value)
}

pub async fn rv_pointer_text(parts: super::RvList<String>) -> String {
    syntax::rv_pointer_text(syntax::RvList::from_shared(parts.into_shared()))
}

pub async fn rv_pointer_parts(pointer: String) -> Result<super::RvList<String>, String> {
    syntax::rv_pointer_parts(pointer).map(|parts| super::RvList::from_shared(parts.into_shared()))
}

#[path = "json_tree.rs"]
mod tree;

fn typed_tree<T: serde::de::DeserializeOwned>(
    target: &mut Option<T>,
    item: Value,
) -> syntax::rv__Read {
    match events::read(tree::Tree(&item)) {
        Ok(value) => {
            *target = Some(value);
            syntax::rv__Read(0, None, false, syntax::RvList::new(Vec::new()))
        }
        Err((cause, events)) => syntax::rv__Read(
            cause.at.unwrap_or(0),
            Some(cause.detail),
            false,
            syntax::RvList::new(events),
        ),
    }
}

pub async fn rv_from_value<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, String> {
    let mut item = None;
    syntax::rv_from_value(value, |selected| typed_tree(&mut item, selected))?;
    Ok(item.expect("successful JSON conversion"))
}

pub async fn rv_decode_at<T: serde::de::DeserializeOwned>(
    value: Value,
    pointer: String,
) -> Result<T, String> {
    let mut item = None;
    syntax::rv_decode_at(value, pointer, |selected| typed_tree(&mut item, selected))?;
    Ok(item.expect("successful JSON selection"))
}
