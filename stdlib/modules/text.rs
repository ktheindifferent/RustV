use rustv_std::RvSlice;

#[path = "text_storage.rs"]
mod storage;
pub use storage::*;

#[path = "text_segments.rs"]
mod segments;
pub use segments::{
    rv_identifier_words, rv_iter_codepoints, rv_iter_lines, rv_iter_lowercase, rv_iter_split,
    rv_iter_trimmed_lines, rv_iter_uppercase, rv_iter_words, Codepoints, Lines, Lowercase, Split,
    TrimmedLines, Uppercase, Words,
};

pub async fn rv_debug_literal(value: String) -> String {
    format!("{value:?}")
}

pub async fn rv_get_range(
    value: String,
    start: u64,
    end: Option<u64>,
    inclusive: bool,
) -> Option<String> {
    value.get_range(start, end, inclusive)
}

pub async fn rv_repeat(value: String, count: u64) -> String {
    if value.is_empty() || count == 1 {
        return value;
    }
    value.repeat(usize::try_from(count).expect("repeat count exceeds platform size"))
}

pub async fn rv_byte_len(value: String) -> u64 {
    value.len() as u64
}

pub async fn rv_ends_with(value: String, suffix: String) -> bool {
    value.ends_with(&suffix)
}
pub async fn rv_starts_with(value: String, prefix: String) -> bool {
    value.starts_with(&prefix)
}

#[path = "decimal.rs"]
mod decimal;
pub use decimal::{rv_decimal, rv_fixed, rv_parse_f32, rv_parse_f64, rv_scientific};
pub async fn rv_lower(value: String) -> String {
    value.to_lowercase()
}
pub async fn rv_upper(value: String) -> String {
    value.to_uppercase()
}

fn scalar(value: u64) -> Option<char> {
    char::from_u32(value.try_into().ok()?)
}

pub async fn rv_is_alphanumeric(value: u64) -> bool {
    scalar(value).is_some_and(char::is_alphanumeric)
}
