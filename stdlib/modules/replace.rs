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
            let separator = u8::try_from(separator).map_err(|_| "expected a byte delimiter")?;
            input.with_reader(|source| {
                let mut writer = BufWriter::new(sink);
                let program = pattern.p_engine;
                let plan = engine::rv__template(program.clone(), replacement, literal);
                let mut record = Vec::new();
                let mut count = 0u64;
                loop {
                    record.clear();
                    if source.read_until(separator, &mut record)? == 0 {
                        break;
                    }
                    let terminated = record.last() == Some(&separator);
                    if terminated {
                        record.pop();
                    }
                    let result = engine::rv__rewrite(
                        program.clone(),
                        Arc::from(record.as_slice()),
                        plan.clone(),
                        limit,
                        u64::MAX,
                    )
                    .ok_or_else(|| std::io::Error::other("regex replacement too large"))?;
                    writer.write_all(&result)?;
                    if terminated {
                        writer.write_all(&[separator])?;
                    }
                    count = count.saturating_add(1);
                }
                writer.flush()?;
                Ok(count)
            })
        })
    }))
}
