// SPDX-License-Identifier: GPL-3.0-only
//! Native Arrow arrays and file handles for the RustV Parquet module.
#![allow(
    dead_code,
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
mod arrays;
mod browser;

use arrow_array::{Array, StringArray};
use arrow_schema::{DataType, Schema};
use parquet::{
    arrow::{arrow_reader::ParquetRecordBatchReaderBuilder, ArrowWriter, ProjectionMask},
    basic::{Compression, ZstdLevel},
    file::properties::WriterProperties,
};
use rustv_std::{prelude::*, worker, RvList};
use std::{
    fs::File,
    path::{Path, PathBuf},
    sync::Arc,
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
            project(&path, names).map_err(|e| format!("cannot read {}: {e}", path.display()))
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
    let columns = fields
        .as_slice()
        .iter()
        .map(arrays::field)
        .collect::<Vec<_>>();
    let schema = Arc::new(Schema::new(columns));
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    let file = output_file::temporary(parent, mode)?;
    let properties = WriterProperties::builder()
        .set_compression(Compression::ZSTD(ZstdLevel::try_new(3)?))
        .set_dictionary_enabled(false)
        .build();
    let mut writer = ArrowWriter::try_new(file.as_file(), schema.clone(), Some(properties))?;
    // Stay on the blocking worker, processing just one row at a time. The
    // RustV decoder reads memory and never enqueues another file operation.
    let mut buffers = arrow_array::builder::StructBuilder::from_fields(schema.fields.clone(), 1);
    for (index, row) in rows.elements().enumerate() {
        let item = rustv_std::block_on(rv__row(fields.clone(), row))
            .map_err(|e| format!("row {}: {e}", index + 1))?;
        arrays::append(&mut buffers, &item)?;
        writer.write(&arrow_array::RecordBatch::from(buffers.finish()))?;
    }
    writer.close()?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    #[cfg(unix)]
    File::open(parent)?.sync_all()?;
    Ok(())
}

fn project(path: &Path, names: RvList<String>) -> Result<RvList<String>, Failure> {
    let builder = browser::reader(path)?;
    if builder.metadata().file_metadata().num_rows() != 1 {
        return Err("expected one Parquet row".into());
    }
    let mut indices = Vec::new();
    for name in names.elements() {
        let mut found = builder
            .schema()
            .fields()
            .iter()
            .enumerate()
            .filter(|(_, f)| f.name() == &name);
        let (i, field) = found
            .next()
            .ok_or_else(|| format!("missing column {name}"))?;
        if found.next().is_some() || field.is_nullable() || field.data_type() != &DataType::Utf8 {
            return Err(format!("expected unique required UTF-8 column {name}").into());
        }
        indices.push(i);
    }
    let mask = ProjectionMask::roots(builder.parquet_schema(), indices);
    let mut reader = builder.with_projection(mask).with_batch_size(1).build()?;
    let batch = reader.next().ok_or("expected one readable row")??;
    if batch.num_rows() != 1 || reader.next().is_some() {
        return Err("expected one readable row".into());
    }
    let mut result = Vec::new();
    for name in names.elements() {
        let col = batch
            .column_by_name(&name)
            .and_then(|v| v.as_any().downcast_ref::<StringArray>())
            .ok_or("missing projected string")?;
        if col.is_null(0) {
            return Err(format!("null {name}").into());
        }
        result.push(col.value(0).into());
    }
    Ok(RvList::new(result))
}
