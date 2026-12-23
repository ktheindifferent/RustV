// SPDX-License-Identifier: GPL-3.0-only
//! Shared UTF-8 ranges and copy-on-write output storage.
use super::View;
use std::convert::TryFrom as _;
use std::sync::Arc;

pub async fn rv_view(value: String) -> View { View::whole(Arc::new(value)) }

pub async fn rv_view_text(value: View) -> String {
    value.into_text()
}

pub async fn rv_subview(value: View, start: u64, end: u64) -> Option<View> {
    let start = usize::try_from(start).ok()?;
    let end = usize::try_from(end).ok()?;
    value.as_str().get(start..end)?;
    Some(value.part(start, end))
}

pub async fn rv_view_len(value: View) -> u64 { value.byte_len() }

pub async fn rv_view_byte(value: View, index: u64) -> Option<u8> {
    value.read_byte(index)
}

pub async fn rv_view_scalar(value: View, offset: u64) -> Option<u32> {
    value.read_scalar(offset)
}

#[derive(Clone, PartialEq, Eq)]
pub struct Builder(Arc<String>);

pub async fn rv_builder() -> Builder { Builder(Arc::new(String::new())) }

pub async fn rv_builder_len(output: Builder) -> u64 { output.0.len() as u64 }

pub async fn rv_builder_reserve(mut output: Builder, additional: u64) -> Result<Builder, String> {
    let extra = usize::try_from(additional).map_err(|_| "text capacity too large".to_owned())?;
    if extra > output.0.capacity() - output.0.len() || (extra != 0 && Arc::strong_count(&output.0) > 1) {
        Arc::make_mut(&mut output.0).try_reserve(extra).map_err(|_| "text capacity too large".to_owned())?;
    }
    Ok(output)
}

pub async fn rv_builder_append(mut output: Builder, value: String) -> Builder {
    if !value.is_empty() {
        if output.0.is_empty() && output.0.capacity() < value.len() {
            output.0 = Arc::new(value);
        } else {
            Arc::make_mut(&mut output.0).push_str(&value);
        }
    }
    output
}

pub async fn rv_builder_append_view(mut output: Builder, value: View) -> Builder {
    let text = value.as_str();
    if !text.is_empty() { Arc::make_mut(&mut output.0).push_str(text); }
    output
}

pub async fn rv_builder_push(mut output: Builder, code: u64) -> Option<Builder> {
    let ch = char::from_u32(u32::try_from(code).ok()?)?;
    Arc::make_mut(&mut output.0).push(ch);
    Some(output)
}

pub async fn rv_builder_truncate(mut output: Builder, end: u64) -> Option<Builder> {
    let end = usize::try_from(end).ok()?;
    if !output.0.is_char_boundary(end) { return None; }
    if end != output.0.len() {
        if let Some(data) = Arc::get_mut(&mut output.0) {
            data.truncate(end);
        } else {
            output.0 = Arc::new(output.0[..end].to_owned());
        }
    }
    Some(output)
}

pub async fn rv_builder_clear(mut output: Builder) -> Builder {
    if let Some(text) = Arc::get_mut(&mut output.0) {
        text.clear();
    } else {
        output.0 = Arc::new(String::new());
    }
    output
}

pub async fn rv_builder_view(output: Builder) -> View { View::whole(output.0) }

pub async fn rv_builder_finish(output: Builder) -> String { Arc::unwrap_or_clone(output.0) }
