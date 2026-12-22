// SPDX-License-Identifier: GPL-3.0-only
//! The public Gitbox Rust API, backed by the RustV application and its SDK.
pub mod archive;
pub mod parquet_export;
#[path = "../../storage/filter_receipt.rs"]
mod receipts;
pub mod research;
#[path = "../../storage/research_policy.rs"]
mod research_policy;
#[allow(dead_code)]
#[path = "../../storage/shard.rs"]
mod shards;
mod worker;

// The standalone Rust adapter can run with just a prebuilt worker and no
// RustV SDK. Shared storage code uses the SDK digest in RustV packages.
use sha1::Digest;
struct Sha1(sha1::Sha1);

impl Sha1 {
    fn new() -> Self {
        Self(sha1::Sha1::new())
    }
    fn update(&mut self, data: impl AsRef<[u8]>) {
        self.0.update(data)
    }
    fn finish(self) -> String {
        format!("{:x}", self.0.finalize())
    }
}

pub mod filter_receipt {
    pub use crate::receipts::{
        FILTERED_RECEIPT_SCHEMA_VERSION, FilteredFinding, FilteredOutcome, FilteredReceipt,
        FilteredReceiptIdentity, load_verified_filtered_receipt, read_filtered_receipt,
        write_filtered_receipt_create_new, write_filtered_receipt_replace,
    };
}
pub mod parquet_shard {
    pub use crate::shards::{
        DEFAULT_TARGET_BYTES, ShardOptions, ShardRepositoryKey, ShardRetireStats, ShardStats,
        VerifiedShardIndex, has_loose_parquet_files, load_verified_shard_index,
        retire_repository_rows, shard_output_directory, shard_parquet_directory,
    };
}
pub fn cli_main() -> std::process::ExitCode {
    match worker::cli() {
        Ok(code) => code.into(),
        Err(error) => {
            eprintln!("gitbox: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
