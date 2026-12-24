// SPDX-License-Identifier: GPL-3.0-only
// Byte snapshots shared by the native and browser SDKs.
mod host {
    pub(super) use crate::storage::{rv_assigned, rv_disk_host, rv_locked, rv_session_backed};
    use std::sync::Arc;

    pub(super) fn rv_float_digits(bits: u64, single: bool) -> String {
        crate::csv_format::codec::rv__float(bits, single)
    }

    pub(super) fn rv_text_data(input: String) -> Arc<[u8]> {
        input.into_bytes().into()
    }

    pub(super) fn rv_length(data: Arc<[u8]>) -> u64 {
        data.len() as u64
    }

    pub(super) fn rv_fragment(data: Arc<[u8]>, start: u64, end: u64) -> String {
        std::str::from_utf8(&data[start as usize..end as usize])
            .expect("scanned JSON spans end at text boundaries")
            .to_owned()
    }

    pub(super) fn rv_joined(
        data: Arc<[u8]>,
        start: u64,
        chunk: Arc<[u8]>,
    ) -> Result<Arc<[u8]>, String> {
        let tail = &data[start as usize..];
        let mut out = Vec::new();
        let size = tail
            .len()
            .checked_add(chunk.len())
            .ok_or("JSON buffer too large")?;
        out.try_reserve_exact(size)
            .map_err(|_| "JSON buffer too large")?;
        out.extend_from_slice(tail);
        out.extend_from_slice(&chunk);
        Ok(out.into())
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/json_scan.rs"));
