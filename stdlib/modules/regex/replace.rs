// SPDX-License-Identifier: GPL-3.0-only
//! Convert between the standard runtime and the shared RustV matcher.
//! A streaming replacement keeps both handles locked for the whole call.
use super::io::{Reader, Writer};
use super::regex_text::engine;
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::{
    io::{BufWriter, Write},
    sync::Arc,
};

pub type Pattern = engine::rv_Pattern;
pub type BytePattern = engine::rv_BytePattern;
pub type Match = engine::rv_Match;

pub async fn rv_compile(pattern: String) -> Result<Pattern, String> {
    engine::rv_compile(pattern)
}

pub async fn rv_is_match(pattern: Pattern, text: String) -> bool {
    engine::rv_is_match(pattern, text)
}

pub async fn rv_find(pattern: Pattern, text: String) -> Option<String> {
    engine::rv_find(pattern, text)
}

pub async fn rv_find_all(pattern: Pattern, text: String) -> RvList<Match> {
    RvList::from_shared(engine::rv_find_all(pattern, text).into_shared())
}

pub async fn rv_captures(pattern: Pattern, text: String) -> Option<RvList<Option<String>>> {
    engine::rv_captures(pattern, text).map(|groups| RvList::from_shared(groups.into_shared()))
}

pub async fn rv_matches_bytes(pattern: BytePattern, input: Arc<[u8]>) -> bool {
    engine::rv_matches_bytes(pattern, input)
}

pub async fn rv_compile_bytes(
    pattern: String,
    ignore_case: bool,
    multiline: bool,
    dot_all: bool,
) -> Result<BytePattern, String> {
    engine::rv_compile_bytes(pattern, ignore_case, multiline, dot_all)
}

pub async fn rv_replace(
    pattern: Pattern,
    input: String,
    replacement: String,
    limit: u64,
    literal: bool,
) -> String {
    engine::rv_replace(pattern, input, replacement, limit, literal)
}

pub fn rv_replace_bytes(
    pattern: BytePattern,
    input: Arc<[u8]>,
    replacement: Arc<[u8]>,
    limit: u64,
    literal: bool,
) -> TaskFuture<Arc<[u8]>> {
    Box::pin(worker(move || {
        engine::rv_replace_bytes(pattern, input, replacement, limit, literal)
    }))
}

/// Preserve every delimiter and a final unterminated record. There is no
/// extra empty record after a trailing delimiter. The limit is per record.
pub fn rv_replace_records(
    pattern: BytePattern,
    input: Reader,
    output: Writer,
    separator: u64,
    replacement: Arc<[u8]>,
    limit: u64,
    literal: bool,
) -> TaskFuture<Result<u64, String>> {
    Box::pin(worker(move || {
        output.with_writer(|sink| {
            // Validate after acquiring the staged writer so every alias is
            // invalidated on failure, even when the reader is also closed.
            engine::rv__separator(separator)?;
            input.with_reader(|source| {
                let mut record = Vec::new();
                let mut writer = BufWriter::new(sink);
                let records = engine::rv_replace_records(
                    pattern,
                    |end| {
                        record.clear();
                        if source
                            .read_until(end, &mut record)
                            .map_err(|e| e.to_string())?
                            == 0
                        {
                            return Ok(None);
                        }
                        let data = record.strip_suffix(&[end]);
                        Ok(Some((Arc::from(data.unwrap_or(&record)), data.is_some())))
                    },
                    |data, end| {
                        writer.write_all(&data).map_err(|e| e.to_string())?;
                        if let Some(byte) = end {
                            writer.write_all(&[byte]).map_err(|e| e.to_string())?;
                        }
                        Ok(())
                    },
                    separator,
                    replacement,
                    limit,
                    literal,
                )
                .map_err(std::io::Error::other)?;
                writer.flush()?;
                Ok(records)
            })
        })
    }))
}
