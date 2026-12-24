// SPDX-License-Identifier: GPL-3.0-only
//! Seek on one open handle. Never reopen the path to fetch a page.
use super::{rv__Catalog as Catalog, rv__Window, Column, Failure, RvList};
use rustv_std::block_on;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
    sync::Arc,
};

pub(super) type Metadata = (u64, RvList<Column>, RvList<(u64, u64, u64)>);
pub(super) type Rows = (rv__Window, u64, RvList<String>);

pub(super) fn open(path: &Path) -> Result<File, Failure> {
    if !std::fs::symlink_metadata(path)?.file_type().is_file() {
        return Err("expected a regular Parquet file".into());
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err("expected a regular Parquet file".into());
    }
    Ok(file)
}

pub(super) fn catalog(file: &mut File) -> Result<Catalog, Failure> {
    let size = file.metadata()?.len();
    let mut header = [0; 4];
    file.rewind()?;
    file.read_exact(&mut header)?;
    let mut tail = [0; 8];
    file.seek(SeekFrom::End(-8))?;
    file.read_exact(&mut tail)?;
    if header != *b"PAR1" || tail[4..] != *b"PAR1" {
        return Err("invalid Parquet file signature".into());
    }
    let len = u32::from_le_bytes(tail[..4].try_into()?) as u64;
    if len > 128 * 1024 * 1024 || len + 12 > size {
        return Err("invalid Parquet footer length".into());
    }
    let offset = size - 8 - len;
    file.seek(SeekFrom::Start(offset))?;
    let mut raw = Vec::new();
    raw.try_reserve_exact(len.try_into()?)?;
    file.take(len).read_to_end(&mut raw)?;
    if raw.len() as u64 != len {
        return Err("truncated Parquet footer".into());
    }
    Ok(block_on(super::rv__catalog(Arc::from(raw), offset))?)
}

pub(super) fn inspect(path: &Path) -> Result<Metadata, Failure> {
    let mut file = open(path)?;
    Ok(block_on(super::rv__summary(catalog(&mut file)?)))
}

use super::{ParquetRecordBatchReaderBuilder, ProjectionMask};
#[path = "values.rs"]
mod values;
pub(super) fn reader(path: &Path) -> Result<ParquetRecordBatchReaderBuilder<File>, Failure> {
    Ok(ParquetRecordBatchReaderBuilder::try_new(open(path)?)?)
}
pub(super) fn read_page(
    path: &Path,
    offset: u64,
    limit: u64,
    columns: RvList<String>,
) -> Result<Rows, Failure> {
    let builder = reader(path)?;
    let total = u64::try_from(builder.metadata().file_metadata().num_rows())?;
    let available = builder
        .schema()
        .fields()
        .iter()
        .map(|f| f.name().clone())
        .collect();
    let window = rustv_std::block_on(super::rv__window(
        offset,
        limit,
        total,
        columns,
        RvList::from_vec(available),
    ))?;
    let expected = usize::try_from(window.p_count)?;
    let mut rows = Vec::new();
    if expected > 0 {
        let indices = window.p_indices.elements().map(|i| i as usize);
        let mask = ProjectionMask::roots(builder.parquet_schema(), indices);
        let batches = builder
            .with_projection(mask)
            .with_offset(usize::try_from(window.p_offset)?)
            .with_limit(expected)
            .with_batch_size(expected.min(1024))
            .build()?;
        for batch in batches {
            let batch = batch?;
            for index in 0..batch.num_rows() {
                let parts = values::row(&batch, index)?;
                rows.push(rustv_std::block_on(super::rv__render(RvList::from_vec(
                    parts,
                )))?);
            }
        }
    }
    Ok((window, total, RvList::from_vec(rows)))
}
