#[path = "text/text_storage.rs"]
mod storage;
pub use storage::*;

#[path = "text/text_segments.rs"]
mod segments;

pub async fn rv_byte_len(value: String) -> u64 {
    value.len() as u64
}
