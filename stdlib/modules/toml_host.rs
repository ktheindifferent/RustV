// SPDX-License-Identifier: GPL-3.0-only
// Node construction and platform limits shared by the two TOML builds.
include!("json/record_nodes.rs");
pub(super) async fn rv_index_limit() -> u64 {
    usize::MAX as u64
}
pub(super) async fn rv_number_text(value: f64) -> String {
    crate::csv_format::codec::rv__float(value.to_bits(), false)
}
