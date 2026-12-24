// SPDX-License-Identifier: GPL-3.0-only
//! Keep one regular file open from metadata inspection through projection.
use super::{rv__Window, Column, Failure, ParquetRecordBatchReaderBuilder, ProjectionMask, RvList};
use std::{fs::File, path::Path};

#[path = "values.rs"]
mod values;

pub(super) type Metadata = (u64, RvList<Column>, RvList<(u64, u64, u64)>);
pub(super) type Rows = (rv__Window, u64, RvList<String>);

pub(super) fn reader(path: &Path) -> Result<ParquetRecordBatchReaderBuilder<File>, Failure> {
    if !std::fs::symlink_metadata(path)?.file_type().is_file() {
        return Err("expected a regular Parquet file".into());
    }
    Ok(ParquetRecordBatchReaderBuilder::try_new(File::open(path)?)?)
}

pub(super) fn inspect(path: &Path) -> Result<Metadata, Failure> {
    let builder = reader(path)?;
    let rows = u64::try_from(builder.metadata().file_metadata().num_rows())?;
    let columns = builder
        .schema()
        .fields()
        .iter()
        .map(|field| Column {
            p_name: field.name().clone(),
            p_data_type: field.data_type().to_string(),
            p_nullable: field.is_nullable(),
        })
        .collect();
    let mut groups = Vec::new();
    for group in builder.metadata().row_groups() {
        groups.push((
            group.num_rows().try_into()?,
            group.compressed_size().try_into()?,
            group.total_byte_size().try_into()?,
        ));
    }
    Ok((rows, RvList::from_vec(columns), RvList::from_vec(groups)))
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
