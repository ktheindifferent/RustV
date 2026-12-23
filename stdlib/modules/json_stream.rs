// SPDX-License-Identifier: GPL-3.0-only
// The scanner owns the cursor. Decode only the exact span it returned
// so callers can retry the original stream with another record type.
pub type Stream = syntax::rv_Stream;

pub async fn rv_stream(text: String) -> Stream {
    syntax::rv_stream(text)
}

pub async fn rv_stream_bytes(data: std::sync::Arc<[u8]>) -> Stream {
    syntax::rv_stream_bytes(data)
}

pub async fn rv_buffer() -> Stream {
    syntax::rv_buffer()
}

pub async fn rv_feed(stream: Stream, chunk: std::sync::Arc<[u8]>) -> Result<Stream, String> {
    syntax::rv_feed(stream, chunk)
}

pub async fn rv_finish(stream: Stream) -> Stream {
    syntax::rv_finish(stream)
}

pub async fn rv_offset(stream: Stream) -> u64 {
    syntax::rv_offset(stream)
}

pub async fn rv_buffered(stream: Stream) -> u64 {
    syntax::rv_buffered(stream)
}

pub async fn rv_raw_array(text: String) -> Result<super::RvList<String>, String> {
    syntax::rv_raw_array(text).map(|items| super::RvList::new(items.into_vec()))
}

pub async fn rv_raw_field(text: String, key: String) -> Result<String, String> {
    syntax::rv_raw_field(text, key)
}

pub async fn rv_next(stream: Stream) -> Result<Option<(Value, Stream)>, String> {
    rv_next_record(stream).await
}

pub async fn rv_next_record<T: serde::de::DeserializeOwned>(
    stream: Stream,
) -> Result<Option<(T, Stream)>, String> {
    let Some((start, end, rest)) = syntax::rv__read_span(stream.clone())? else {
        return Ok(None);
    };
    let record = &stream.p_data[start as usize..end as usize];
    let item = decode_json(record, "$").map_err(|e| syntax::rv__record_error(stream, start, e))?;
    Ok(Some((item, rest)))
}

pub async fn rv_decode_lines<T: serde::de::DeserializeOwned>(
    text: String,
) -> Result<super::RvList<T>, String> {
    let mut result = Vec::new();
    for (row, line) in text.lines().enumerate() {
        if line.bytes().all(|b| matches!(b, b' ' | b'\r' | b'\t')) {
            continue;
        }
        let value =
            decode_json(line.as_bytes(), "$").map_err(|e| format!("JSON line {}: {e}", row + 1))?;
        result.push(value);
    }
    Ok(super::RvList::from_vec(result))
}

pub async fn rv_encode_lines<T: serde::Serialize>(
    values: super::RvList<T>,
) -> Result<String, String> {
    let mut text = Vec::new();
    for (i, item) in values.as_slice().iter().enumerate() {
        serde_json::to_writer(&mut text, item).map_err(|e| format!("JSON line {}: {e}", i + 1))?;
        text.push(b'\n');
    }
    String::from_utf8(text).map_err(|err| err.to_string())
}
