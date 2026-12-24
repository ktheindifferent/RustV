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
    syntax::rv_raw_array(text).map(|items| super::RvList::from_shared(items.into_shared()))
}

pub async fn rv_raw_field(text: String, key: String) -> Result<String, String> {
    syntax::rv_raw_field(text, key)
}

pub async fn rv_next(stream: Stream) -> Result<Option<(Value, Stream)>, String> {
    syntax::rv_next(stream)
}

#[allow(unused, nonstandard_style)]
mod records {
    use crate as rustv_modules;
    use rustv_std::prelude::*;

    mod host {
        use super::super::{syntax, typed, Stream};
        use std::sync::Arc;

        pub(super) async fn rv_ready_record(
            stream: Stream,
        ) -> Result<Option<(Arc<[u8]>, u64, u64, Stream)>, String> {
            Ok(syntax::rv__read_span(stream)?
                .map(|(start, end, rest)| (rest.p_data.clone(), start, end, rest)))
        }

        pub(super) async fn rv_record_issue(stream: Stream, start: u64, issue: String) -> String {
            syntax::rv__record_error(stream, start, issue)
        }

        pub(super) async fn rv_decode_range<T: serde::de::DeserializeOwned>(
            data: Arc<[u8]>,
            start: u64,
            end: u64,
        ) -> Result<T, String> {
            let mut item = None;
            syntax::rv__typed_range(data, start, end, |src, at| typed(&mut item, src, at))?;
            Ok(item.expect("successful JSON read"))
        }
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/json_records.rs"));
}

pub use records::{rv_decode_lines, rv_next_record};
