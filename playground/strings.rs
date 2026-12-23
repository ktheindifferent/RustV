// SPDX-License-Identifier: GPL-3.0-only
//! Share Unicode, literal and number formatting rules with the native SDK.
use super::{flag, integers, number, real, text, Reply, MAX_ITEMS, MAX_TEXT};
use crate::{text_ops as strings, RvList};
use serde_json::{json, Value};

fn items(values: RvList<String>) -> Reply {
    if values.len() > MAX_ITEMS {
        return Err("collection is too large for the playground".into());
    }
    Ok(json!(values.into_vec()))
}

// Scalar predicates also run inside character loops.
#[no_mangle]
pub extern "C" fn text_is_whitespace(value: u64) -> bool {
    crate::unicode::shared::text_values::rv_is_whitespace(value)
}

#[no_mangle]
pub extern "C" fn text_is_alphanumeric(value: u64) -> bool {
    crate::unicode::shared::text_values::rv_is_alphanumeric(value)
}

// Three 21-bit scalars fit in a single positive WebAssembly i64.
// A view can stop between expansions without buffering the whole string.
#[no_mangle]
pub extern "C" fn text_case_map(value: u32, upper: bool) -> u64 {
    let (a, b, c) = crate::unicode::shared::text_values::rv__case_one(u64::from(value), upper);
    a | (b << 21) | (c << 42)
}

fn pair(value: Option<strings::SplitPair>) -> Reply {
    Ok(json!(value.map(|p| (p.p_first, p.p_second))))
}

pub(super) async fn dispatch(op: &str, args: &Value) -> Reply {
    let (a, b, c) = (&args[1], &args[2], &args[3]);
    match op {
        "text.lower" => Ok(json!(strings::rv_lower(text(a)?).await)),
        "text.upper" => Ok(json!(strings::rv_upper(text(a)?).await)),
        "text.trim" => Ok(json!(strings::rv_trim(text(a)?).await)),
        "text.trim_end" => Ok(json!(strings::rv_trim_end(text(a)?).await)),
        "text.ascii_lower" => Ok(json!(strings::rv_ascii_lower(text(a)?).await)),
        "text.ascii_hex" => Ok(json!(strings::rv_ascii_hex(text(a)?).await)),
        "text.ascii_digits" => Ok(json!(strings::rv_ascii_digits(text(a)?).await)),
        "text.has_control" => Ok(json!(strings::rv_has_control(text(a)?).await)),
        "text.has_control_except" => Ok(json!(
            strings::rv_has_control_except(text(a)?, text(b)?).await
        )),
        "text.char_count" => Ok(json!(strings::rv_char_count(text(a)?).await)),
        "text.nonspace_count" => Ok(json!(strings::rv_nonspace_count(text(a)?).await)),
        "text.strip_prefix" => Ok(json!(strings::rv_strip_prefix(text(a)?, text(b)?).await)),
        "text.strip_suffix" => Ok(json!(strings::rv_strip_suffix(text(a)?, text(b)?).await)),
        "text.strip_edges" => Ok(json!(
            strings::rv_strip_edges(text(a)?, text(b)?, text(c)?).await?
        )),
        "text.first_segment" => Ok(json!(strings::rv_first_segment(text(a)?, text(b)?).await)),
        "text.last_segment" => Ok(json!(strings::rv_last_segment(text(a)?, text(b)?).await)),
        "text.split_once" => items(strings::rv_split_once(text(a)?, text(b)?).await?),
        "text.rsplit_once" => pair(strings::rv_rsplit_once(text(a)?, text(b)?).await),
        "text.find" => Ok(json!(strings::rv_find(text(a)?, text(b)?).await)),
        "text.rfind" => Ok(json!(strings::rv_rfind(text(a)?, text(b)?).await)),
        // Unlike a byte offset into bounded input, a parsed word may
        // exceed the exact integer range of a JavaScript number.
        "text.parse_u64" => Ok(json!(strings::rv_parse_u64(text(a)?)
            .await
            .map(|n| n.to_string()))),
        "text.parse_radix" => Ok(json!(strings::rv_parse_radix(text(a)?, number(b)?)
            .await
            .map(|n| n.to_string()))),
        "text.radix" => Ok(json!(
            strings::rv_radix(number(a)?, number(b)?, number(c)?, flag(&args[4])?).await?
        )),
        "text.from_codepoint" => Ok(json!(strings::rv_from_codepoint(number(a)?).await)),
        "text.codepoint" => Ok(json!(strings::rv_codepoint(text(a)?).await)),
        "text.from_codepoints" => Ok(json!(strings::rv_from_codepoints(integers(a)?).await)),
        "text.char_offset" => Ok(json!(strings::rv_char_offset(text(a)?, number(b)?).await)),
        "text.char_index" => Ok(json!(strings::rv_char_index(text(a)?, number(b)?).await)),
        "text.char_at" => Ok(json!(strings::rv_char_at(text(a)?, number(b)?).await)),
        "text.slice_chars" => Ok(json!(
            strings::rv_slice_chars(text(a)?, number(b)?, number(c)?).await
        )),
        "text.replace_chars" => Ok(json!(
            strings::rv_replace_chars(text(a)?, number(b)?, number(c)?, text(&args[4])?,).await
        )),
        "text.split_at_char" => pair(strings::rv_split_at_char(text(a)?, number(b)?).await),
        "text.take_chars" => Ok(json!(strings::rv_take_chars(text(a)?, number(b)?).await)),
        "text.drop_chars" => Ok(json!(strings::rv_drop_chars(text(a)?, number(b)?).await)),
        "text.ellipsize" => Ok(json!(
            strings::rv_ellipsize(text(a)?, number(b)?, text(c)?).await
        )),
        "text.lines" => {
            let value = text(a)?;
            if value.lines().nth(MAX_ITEMS).is_some() {
                return Err("collection is too large for the playground".into());
            }
            items(strings::rv_lines(value).await)
        }
        "text.codepoints" => {
            let value = text(a)?;
            if value.chars().nth(MAX_ITEMS).is_some() {
                return Err("collection is too large for the playground".into());
            }
            Ok(json!(strings::rv_codepoints(value).await.into_vec()))
        }
        "text.alnum_count" => Ok(json!(strings::rv_alnum_count(text(a)?).await)),
        "text.alphanumeric" => Ok(json!(strings::rv_alphanumeric(text(a)?).await)),
        "text.clean_lines" => Ok(json!(strings::rv_clean_lines(text(a)?, number(b)?).await)),
        "text.contains_any" => Ok(json!(
            strings::rv_contains_any(text(a)?, integers(b)?).await
        )),
        "text.trim_start" => Ok(json!(strings::rv_trim_start(text(a)?).await)),
        "text.dedent" => Ok(json!(strings::rv_dedent(text(a)?).await)),
        "text.wrap" => items(strings::rv_wrap(text(a)?, number(b)?).await?),
        "text.debug_literal" => Ok(json!(strings::rv_debug_literal(text(a)?).await)),
        "text.identifier_words" => items(strings::rv_identifier_words(text(a)?).await),
        "text.portable_name" => Ok(json!(strings::rv_portable_name(text(a)?).await)),
        "text.split_delimiters" => items(strings::rv_split_delimiters(text(a)?, text(b)?).await),
        "text.strip_extension" => Ok(json!(strings::rv_strip_extension(text(a)?).await)),
        "text.trim_ascii_identifier" => Ok(json!(
            strings::rv_trim_ascii_identifier(text(a)?, text(b)?).await
        )),
        "text.trim_end_slashes" => Ok(json!(strings::rv_trim_end_slashes(text(a)?).await)),
        "text.truncate_utf8" => Ok(json!(strings::rv_truncate_utf8(text(a)?, number(b)?).await)),
        "text.char_windows" => {
            let value = text(a)?;
            let width = number(b)?;
            let limit = number(c)?;
            // Overlap can turn a small input into a quadratic amount of
            // output. Bound both the list and the copies before allocating.
            let len = value.chars().count() as u64;
            if width == 0 || width > len || limit == 0 {
                return Ok(json!([]));
            }
            let count = limit.min(len - width + 1);
            if count > MAX_ITEMS as u64 || width * count > MAX_TEXT as u64 {
                return Err(
                    "text.char_windows exceeds the playground limit. Use a smaller width or limit."
                        .into(),
                );
            }
            items(strings::rv_char_windows(value, width, count).await)
        }
        "text.escape_html" => Ok(json!(strings::rv_escape_html(text(a)?).await)),
        // Parse exactly once at f32 precision. Widen before transport so
        // JavaScript receives the exact binary value, including signed zero.
        "text.parse_f32" => Ok(json!(strings::rv_parse_f32(text(a)?)
            .await
            .map(|x| f64::from(x).to_string()))),
        "text.parse_f64" => Ok(json!(strings::rv_parse_f64(text(a)?)
            .await
            .map(|x| x.to_string()))),
        "text.fixed" => Ok(json!(strings::rv_fixed(real(a)?, number(b)?).await?)),
        "text.scientific" => Ok(json!(strings::rv_scientific(real(a)?, number(b)?).await?)),
        "text.decimal" => Ok(json!(strings::rv_decimal(real(a)?).await)),
        "text.decimal32" => Ok(json!(strings::rv_decimal32(real(a)? as f32).await)),
        _ => Err(format!("unknown text operation {op}")),
    }
}
