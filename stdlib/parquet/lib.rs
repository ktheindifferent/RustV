// SPDX-License-Identifier: GPL-3.0-only
//! Native file handles and codec buffers for RustV Parquet.
#![allow(
    dead_code,
    unused_imports, // Private host declarations in the generated module.
    unused_variables, // The shared calendar formatter also builds with earlier compilers.
    unused_parens,
    unused_braces,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals
)]
#[path = "../output_file.rs"]
mod output_file;
#[allow(unused_imports, unused_variables)]
mod numbers {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/parquet_number.rs"));
}
mod browser;
#[doc(hidden)]
pub mod storage;
mod writer;

use rustv_std::{prelude::*, worker, RvList};
use std::{
    fs::File,
    path::{Path, PathBuf},
};

include!(concat!(env!("RUSTV_CORE_DIR"), "/parquet.rs"));

pub type Field = rv_Field;
pub type FileInfo = rv_FileInfo;
pub type RowGroup = rv_RowGroup;
pub type Column = rv_Column;
pub type Page = rv_Page;
type Failure = Box<dyn std::error::Error>;

mod host {
    use super::*;

    pub(super) async fn rv_number(bits: u64, single: bool) -> String {
        numbers::rv__page_number(bits, single)
    }

    pub(super) async fn rv_parse_row(source: String) -> Result<rustv_modules::json::Value, String> {
        rustv_modules::json::parse_row(source)
    }

    pub(super) fn rv_store(
        path: PathBuf,
        fields: RvList<Field>,
        rows: RvList<String>,
        mode: u64,
    ) -> TaskFuture<Result<(), String>> {
        Box::pin(worker(move || {
            write(&path, fields, rows, mode)
                .map_err(|e| format!("cannot write {}: {e}", path.display()))
        }))
    }

    pub(super) fn rv_strings(
        path: PathBuf,
        names: RvList<String>,
    ) -> TaskFuture<Result<RvList<String>, String>> {
        Box::pin(worker(move || {
            browser::project(&path, names)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))
        }))
    }

    pub(super) fn rv_metadata(path: PathBuf) -> TaskFuture<Result<browser::Metadata, String>> {
        Box::pin(worker(move || {
            browser::inspect(&path).map_err(|e| format!("cannot inspect {}: {e}", path.display()))
        }))
    }

    pub(super) fn rv_fetch(
        path: PathBuf,
        offset: u64,
        limit: u64,
        names: RvList<String>,
    ) -> TaskFuture<Result<browser::Rows, String>> {
        Box::pin(worker(move || {
            browser::read_page(&path, offset, limit, names)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))
        }))
    }
}

fn write(
    path: &Path,
    fields: RvList<Field>,
    rows: RvList<String>,
    mode: u64,
) -> Result<(), Failure> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    let file = output_file::temporary(parent, mode)?;
    writer::write(file.as_file(), fields, rows)?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    #[cfg(unix)]
    File::open(parent)?.sync_all()?;
    Ok(())
}
