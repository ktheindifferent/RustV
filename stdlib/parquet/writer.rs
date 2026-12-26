// SPDX-License-Identifier: GPL-3.0-only
//! Staged file I/O for the RustV Parquet writer. Keep only the current
//! group and a single compressed page in addition to the file metadata.
use crate::{
    rv__Cell as Cell, rv__Layout as Layout, rv__PageOp as PageOp, rv__footer, rv__layout,
    rv__write_batches, rv__write_group, Failure, Field,
};
use rustv_modules::io::{flush_stream, write_span};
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
                write_span(&mut self.output, &header)?;
                write_span(&mut self.output, &self.buffer)?;
                Ok(0)
            }
        }
    }
}

impl<W: Write> Writer<W> {
    pub(super) fn new(mut output: W, fields: RvList<Field>) -> Result<Self, Failure> {
        let layout = block_on(rv__layout(fields))?;
        write_span(&mut output, b"PAR1")?;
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
        Ok(block_on(self.append(RvList::from_vec(cells)))?)
    }

    async fn append(&mut self, cells: RvList<Cell>) -> Result<(), String> {
        if cells.as_slice().is_empty() {
            return Ok(());
        }
        let (offset, rows, metadata) =
            rv__write_group(self.layout.clone(), self.offset, self.rows, cells, &mut *self).await?;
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
        write_span(&mut self.output, &footer)?;
        flush_stream(&mut self.output)?;
        Ok(self.output)
    }
}

impl<W: Write> rustv_std::RvAction<(RvList<Cell>,), Result<(), String>> for Writer<W> {
    async fn rv_invoke(&mut self, (rows,): (RvList<Cell>,)) -> Result<(), String> {
        self.append(rows).await
    }
}

pub(super) fn write(
    output: impl Write,
    fields: RvList<Field>,
    rows: RvList<String>,
) -> Result<(), Failure> {
    let mut writer = Writer::new(output, fields.clone())?;
    block_on(rv__write_batches(fields, rows, &mut writer))?;
    writer.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{self, ErrorKind};

    // Interrupt both the first write and the final flush. A short write
    // can split a signature, a header, a compressed block or the footer.
    #[derive(Default)]
    struct Chopped {
        bytes: Vec<u8>,
        calls: usize,
        flushes: usize,
    }

    impl Write for Chopped {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.calls += 1;
            if self.calls % 7 == 1 {
                return Err(ErrorKind::Interrupted.into());
            }
            let len = bytes.len().min(3);
            self.bytes.extend_from_slice(&bytes[..len]);
            Ok(len)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            if self.flushes == 1 {
                return Err(ErrorKind::Interrupted.into());
            }
            Ok(())
        }
    }

    #[test]
    fn interrupted_page_writes_and_flush_preserve_every_byte() {
        let field = block_on(crate::rv_boolean("b".into(), false));
        let fields = RvList::from_vec(vec![field]);
        let rows = RvList::from_vec(vec![r#"{"b":false}"#.into(), r#"{"b":true}"#.into()]);
        let mut expected = Vec::new();
        write(&mut expected, fields.clone(), rows.clone()).unwrap();
        let mut out = Chopped::default();
        write(&mut out, fields, rows).unwrap();
        assert!(out.calls > 7);
        assert_eq!(out.flushes, 2);
        assert_eq!(out.bytes, expected);
    }
}
