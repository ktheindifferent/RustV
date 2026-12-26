// SPDX-License-Identifier: GPL-3.0-only
//! Staged file I/O for the RustV Parquet writer. Keep only the current
//! group and a single compressed page in addition to the file metadata.
use crate::{
    rv__Cell as Cell, rv__Layout as Layout, rv__PageOp as PageOp, rv__footer, rv__layout, rv__row,
    rv__write_group, Failure, Field,
};
use rustv_std::{block_on, RvList};
use std::{
    io::{Cursor, Write},
    sync::Arc,
};
use zstd::{bulk::Compressor, zstd_safe::compress_bound};

pub(super) struct Writer<W> {
    output: W,
    layout: Layout,
    offset: u64,
    rows: u64,
    groups: Vec<Arc<[u8]>>,
    encoder: Compressor<'static>,
    buffer: Vec<u8>,
}

impl<W: Write> rustv_std::RvAction<(PageOp,), Result<u64, String>> for Writer<W> {
    async fn rv_invoke(&mut self, (op,): (PageOp,)) -> Result<u64, String> {
        match op {
            PageOp::v_Pack(data) => {
                self.buffer.clear();
                self.buffer.try_reserve(compress_bound(data.len())).map_err(|e| e.to_string())?;
                self.encoder
                    .compress_to_buffer(&data, &mut Cursor::new(&mut self.buffer))
                    .map_err(|e| e.to_string())?;
                Ok(self.buffer.len() as u64)
            }
            PageOp::v_Emit(header) => {
                self.output.write_all(&header).map_err(|e| e.to_string())?;
                self.output.write_all(&self.buffer).map_err(|e| e.to_string())?;
                Ok(0)
            }
        }
    }
}

impl<W: Write> Writer<W> {
    pub(super) fn new(mut output: W, fields: RvList<Field>) -> Result<Self, Failure> {
        let layout = block_on(rv__layout(fields))?;
        output.write_all(b"PAR1")?;
        Ok(Self {
            output,
            layout,
            offset: 4,
            rows: 0,
            groups: Vec::new(),
            encoder: Compressor::new(3)?,
            buffer: Vec::new(),
        })
    }

    pub(super) fn group(&mut self, cells: Vec<Cell>) -> Result<(), Failure> {
        if cells.is_empty() {
            return Ok(());
        }
        let (offset, rows, metadata) = block_on(rv__write_group(
            self.layout.clone(),
            self.offset,
            self.rows,
            RvList::from_vec(cells),
            &mut *self,
        ))?;
        self.offset = offset;
        self.rows = rows;
        self.groups.push(metadata);
        Ok(())
    }

    pub(super) fn finish(self) -> Result<W, Failure> {
        self.finish_with(RvList::from_vec(Vec::new()))
    }

    pub(super) fn finish_with(mut self, entries: RvList<(String, String)>) -> Result<W, Failure> {
        let footer = block_on(rv__footer(
            self.layout,
            self.rows,
            RvList::from_vec(self.groups),
            entries,
        ))?;
        self.output.write_all(&footer)?;
        self.output.flush()?;
        Ok(self.output)
    }
}

pub(super) fn write(
    output: impl Write,
    fields: RvList<Field>,
    rows: RvList<String>,
) -> Result<(), Failure> {
    let mut writer = Writer::new(output, fields.clone())?;
    let mut cells = Vec::new();
    let mut size = 0;
    for (index, row) in rows.as_slice().iter().enumerate() {
        if cells.len() >= 8192 || size >= 8 * 1024 * 1024 {
            writer.group(std::mem::take(&mut cells))?;
            size = 0;
        }
        size += row.len();
        cells.push(
            block_on(rv__row(fields.clone(), row.clone()))
                .map_err(|e| format!("row {}: {e}", index + 1))?,
        );
    }
    writer.group(cells)?;
    writer.finish()?;
    Ok(())
}
