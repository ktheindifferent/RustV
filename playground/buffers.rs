// SPDX-License-Identifier: GPL-3.0-only
//! Keep byte offsets, malformed text and multi-byte separators identical
//! to native builds. Buffers cross the SDK boundary as hexadecimal.
use super::{bytes, flag, number, text, wire_hex, Reply, MAX_ITEMS};
use crate::byte_ops as buffer;
use super::{reply, Value};

pub(super) async fn dispatch(op: &str, args: &Value) -> Reply {
    let data = bytes(&args[1])?;
    let second = &args[2];
    match op {
        "bytes.plain_utf8" => reply(buffer::rv_plain_utf8(data).await),
        "bytes.valid_utf8" => reply(buffer::rv_valid_utf8(data).await),
        "bytes.utf8_lossy" => reply(buffer::rv_utf8_lossy(data).await),
        "bytes.histogram" => reply(buffer::rv_histogram(data).await.into_vec()),
        "bytes.contains_any" => reply(buffer::rv_contains_any(data, bytes(second)?).await),
        "bytes.all_in_set" => reply(buffer::rv_all_in_set(data, bytes(second)?).await),
        "bytes.contains_window" => {
            let width = number(second)?;
            if width == 0 {
                return Err("window size must be non-zero".into());
            }
            reply(buffer::rv_contains_window(data, width, bytes(&args[3])?).await)
        }
        "bytes.find" => reply(buffer::rv_find(data, bytes(second)?).await),
        "bytes.rfind" => reply(buffer::rv_rfind(data, bytes(second)?).await),
        "bytes.strip_prefix" => reply(buffer::rv_strip_prefix(data, bytes(second)?)
            .await
            .map(wire_hex)),
        "bytes.strip_suffix" => reply(buffer::rv_strip_suffix(data, bytes(second)?)
            .await
            .map(wire_hex)),
        "bytes.split_once" | "bytes.rsplit_once" => {
            let separator = bytes(second)?;
            let pair = if op == "bytes.split_once" {
                buffer::rv_split_once(data, separator).await
            } else {
                buffer::rv_rsplit_once(data, separator).await
            };
            reply(pair.map(|p| [wire_hex(p.p_first), wire_hex(p.p_second)]))
        }
        "bytes.ascii_runs" => {
            // Request one extra item to distinguish an oversized report
            // from a large limit that only produces a few results.
            let report = buffer::rv_ascii_runs(
                data,
                text(second)?,
                number(&args[3])?,
                number(&args[4])?,
                number(&args[5])?,
                number(&args[6])?.min(MAX_ITEMS as u64 + 1),
                flag(&args[7])?,
            )
            .await?;
            if report.p_entries.len() > MAX_ITEMS {
                return Err("too many run previews for the playground".into());
            }
            let rows: Vec<_> = report
                .p_entries
                .into_vec()
                .into_iter()
                .map(|row| (row.p_offset, row.p_length, row.p_text))
                .collect();
            reply((report.p_total, rows))
        }
        _ => Err(format!("unknown byte operation {op}")),
    }
}
