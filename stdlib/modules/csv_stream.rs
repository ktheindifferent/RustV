// SPDX-License-Identifier: GPL-3.0-only
//! Buffered binary-safe CSV I/O and csv-index random access. The shared
//! handles serialize operations, and all device access runs off the executor.
use crate::csv_format::{codec, from_rows, Dialect, Row, Rows};
use crate::csv_typed::{check_header, column_names, decode_record, Record};
use crate::io::{rv_commit, rv_stage, rv_stdout, Writer};
use ::csv::ByteRecord;
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::any::TypeId;
use std::cell::RefCell;
use std::fs::File;
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

// The RustV reader holds the current block, its position and header.
// Return a block on demand. An empty block marks end of input.
fn read_block(input: &mut impl Read) -> Result<Arc<[u8]>, String> {
    let mut block = vec![0; 32768];
    let size = loop {
        match input.read(&mut block) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            answer => break answer.map_err(|e| e.to_string())?,
        }
    };
    block.truncate(size);
    Ok(block.into())
}

type Fields = codec::RvList<Arc<[u8]>>;
struct Records<R> {
    source: R,
    cursor: codec::rv__Stream,
}

impl<R: Read> Records<R> {
    fn new(source: R, dialect: Dialect) -> Result<Self, String> {
        Ok(Self {
            source,
            cursor: codec::rv__stream(dialect)?,
        })
    }

    fn has_headers(&self) -> bool {
        self.cursor.p_reader.p_format.p_headers
    }

    fn advance(&mut self, header: bool) -> Result<(), String> {
        self.cursor =
            codec::rv__advance(self.cursor.clone(), header, || read_block(&mut self.source));
        match self.cursor.p_reader.p_error.take() {
            Some(problem) => Err(problem),
            None => Ok(()),
        }
    }

    fn headers(&mut self) -> Result<Fields, String> {
        self.advance(true)?;
        Ok(self
            .cursor
            .p_first
            .clone()
            .unwrap_or_else(|| Fields::new(Vec::new())))
    }

    fn next(&mut self) -> Result<Option<Fields>, String> {
        self.advance(false)?;
        let reader = &self.cursor.p_reader;
        Ok(reader.p_ready.then(|| reader.p_fields.clone()))
    }

    fn position(&self) -> codec::rv__Location {
        self.cursor.p_reader.p_start
    }
}

impl<R: Read + Seek> Records<R> {
    fn seek(&mut self, offset: u64, record: u64) -> Result<(), String> {
        self.headers()?;
        self.source
            .seek(SeekFrom::Start(offset))
            .map_err(|e| e.to_string())?;
        self.cursor = codec::rv__seek(self.cursor.clone(), offset, record);
        Ok(())
    }
}

fn into_row(fields: Fields) -> Row {
    RvList::new(fields.into_vec())
}

struct Source(Option<File>);

impl Read for Source {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match &mut self.0 {
            Some(file) => file.read(buf),
            None => io::stdin().read(buf),
        }
    }
}

impl Seek for Source {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.0
            .as_mut()
            .ok_or_else(|| io::Error::other("stdin is not seekable"))?
            .seek(pos)
    }
}

trait Seekable: Read + Seek + Send {}
impl<T: Read + Seek + Send> Seekable for T {}

mod index_format {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/csv_index.rs"));
}
use index_format::rustv as offsets;

struct Index {
    source: Box<dyn Seekable>,
    layout: offsets::rv_Index,
}

fn read_word(file: &mut dyn Seekable, at: SeekFrom) -> Result<offsets::rv_Word, String> {
    let mut word = [0; 8];
    file.seek(at)
        .and_then(|_| file.read_exact(&mut word))
        .map_err(|e| e.to_string())?;
    Ok(offsets::RvArray(word))
}

impl Index {
    fn open(
        mut source: impl Seekable + 'static,
        length: u64,
        size: u64,
        headers: bool,
    ) -> Result<Self, String> {
        let trailer = read_word(&mut source, SeekFrom::End(-8))?;
        let layout = offsets::rv_open(trailer, length, size, headers)?;
        Ok(Self {
            source: Box::new(source),
            layout,
        })
    }
}

fn create_index(reader: &mut Records<File>, out: &mut impl Write) -> Result<(), String> {
    let header = if reader.has_headers() && !reader.headers()?.as_slice().is_empty() {
        Some(reader.position().p_offset)
    } else {
        None
    };
    let input = RefCell::new(reader);
    let output = RefCell::new(out);
    offsets::rv_create(
        header,
        || {
            let mut reader = input.borrow_mut();
            Ok(reader.next()?.map(|_| reader.position().p_offset))
        },
        |word| {
            output
                .borrow_mut()
                .write_all(&word.0)
                .map_err(|e| e.to_string())
        },
    )
}

struct Cursor {
    reader: Records<Source>,
    index: Option<Index>,
    pending: Option<String>,
    checked: Option<TypeId>,
}

impl Cursor {
    fn count(&self) -> Option<u64> {
        self.index.as_ref().map(|i| offsets::rv_rows(i.layout))
    }

    fn advance(&mut self) -> Result<Option<Fields>, String> {
        if let Some(error) = self.pending.take() {
            return Err(error);
        }
        self.reader.next()
    }

    fn seek(&mut self, row: u64) -> Result<(), String> {
        let index = self.index.as_mut().ok_or("CSV reader has no index")?;
        let entry = offsets::rv_entry(index.layout, row)?;
        let word = read_word(&mut *index.source, SeekFrom::Start(entry.p_offset))?;
        let size = self
            .reader
            .source
            .0
            .as_ref()
            .unwrap()
            .metadata()
            .map_err(|e| e.to_string())?
            .len();
        self.reader
            .seek(offsets::rv_position(word, size)?, entry.p_record)?;
        self.pending = None;
        Ok(())
    }
}

#[derive(Clone)]
pub struct Input(Arc<Mutex<Cursor>>);

impl Input {
    fn with<T: Send + 'static>(
        self,
        f: impl FnOnce(&mut Cursor) -> Result<T, String> + Send + 'static,
    ) -> TaskFuture<Result<T, String>> {
        Box::pin(worker(move || {
            let mut cursor = self.0.lock().map_err(|e| e.to_string())?;
            f(&mut cursor)
        }))
    }
}

fn modified(file: &std::fs::Metadata) -> Result<offsets::rv_Modified, String> {
    let time = file.modified().map_err(|e| e.to_string())?;
    let (before, span) = match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(span) => (false, span),
        Err(error) => (true, error.duration()),
    };
    Ok((before, span.as_secs(), u64::from(span.subsec_nanos())))
}

fn open(
    file: Option<PathBuf>,
    dialect: Dialect,
    index: Option<PathBuf>,
    show_path: bool,
) -> Result<Input, String> {
    let source = file
        .map(|p| {
            File::open(&p).map_err(|e| {
                if show_path {
                    format!("failed to open {}: {e}", p.display())
                } else {
                    e.to_string()
                }
            })
        })
        .transpose()?;
    let reader = Records::new(Source(source), dialect)?;
    let index = if let Some(path) = index {
        let file = File::open(path).map_err(|e| e.to_string())?;
        let metadata = file.metadata().map_err(|e| e.to_string())?;
        let input = reader
            .source
            .0
            .as_ref()
            .ok_or("Cannot use <stdin> with indexes")?;
        let data = input.metadata().map_err(|e| e.to_string())?;
        offsets::rv_check_age(modified(&data)?, modified(&metadata)?)?;
        Some(Index::open(
            file,
            metadata.len(),
            data.len(),
            reader.has_headers(),
        )?)
    } else {
        None
    };
    Ok(Input(Arc::new(Mutex::new(Cursor {
        reader,
        index,
        pending: None,
        checked: None,
    }))))
}

pub fn rv_reader(file: Option<PathBuf>, dialect: Dialect) -> TaskFuture<Result<Input, String>> {
    Box::pin(worker(move || open(file, dialect, None, true)))
}

pub fn rv_indexed(
    file: PathBuf,
    index: PathBuf,
    dialect: Dialect,
) -> TaskFuture<Result<Input, String>> {
    Box::pin(worker(move || open(Some(file), dialect, Some(index), true)))
}

/// Build a temporary offset table only. The original file descriptor is
/// rewound and kept open for all subsequent reads.
pub fn rv_index_memory(file: PathBuf, dialect: Dialect) -> TaskFuture<Result<Input, String>> {
    Box::pin(worker(move || {
        let source = File::open(file).map_err(|e| e.to_string())?;
        let mut reader = Records::new(source, dialect.clone())?;
        let mut offsets = Vec::new();
        create_index(&mut reader, &mut offsets)?;
        let mut source = reader.source;
        source.rewind().map_err(|e| e.to_string())?;
        let size = source.metadata().map_err(|e| e.to_string())?.len();
        let length = offsets.len() as u64;
        let index = Index::open(io::Cursor::new(offsets), length, size, dialect.p_headers)?;
        Ok(Input(Arc::new(Mutex::new(Cursor {
            reader: Records::new(Source(Some(source)), dialect)?,
            index: Some(index),
            pending: None,
            checked: None,
        }))))
    }))
}

pub fn rv_lookup(input: Input, positions: RvList<u64>) -> TaskFuture<Result<Rows, String>> {
    input.with(move |c| {
        codec::rv__lookup(codec::RvList::new(positions.into_vec()), |position| {
            c.seek(position)?;
            c.advance()
        })
        .map(from_rows)
    })
}

pub fn rv_headers(input: Input) -> TaskFuture<Result<Row, String>> {
    input.with(|c| c.reader.headers().map(into_row))
}

pub fn rv_index_count(input: Input) -> TaskFuture<Result<Option<u64>, String>> {
    input.with(|c| Ok(c.count()))
}

pub fn rv_seek(input: Input, row: u64) -> TaskFuture<Result<(), String>> {
    input.with(move |c| c.seek(row))
}

pub fn rv_read_record<T: Record + serde::de::DeserializeOwned + Send + 'static>(
    input: Input,
) -> TaskFuture<Result<Option<T>, String>> {
    input.with(|c| {
        let header = if c.reader.has_headers() {
            let fields = c.reader.headers()?;
            let labels = ByteRecord::from_iter(fields.as_slice());
            if c.checked != Some(TypeId::of::<T>()) {
                check_header::<T>(&labels)?;
                c.checked = Some(TypeId::of::<T>());
            }
            Some(labels)
        } else {
            None
        };
        let Some(fields) = c.advance()? else {
            return Ok(None);
        };
        let mut row = ByteRecord::from_iter(fields.as_slice());
        let mut position = ::csv::Position::new();
        position.set_record(c.reader.position().p_record);
        row.set_position(Some(position));
        decode_record(&row, header.as_ref()).map(Some)
    })
}

pub fn rv_read(input: Input) -> TaskFuture<Result<Option<Row>, String>> {
    input.with(|c| Ok(c.advance()?.map(into_row)))
}

pub fn rv_read_many(input: Input, limit: u64) -> TaskFuture<Result<Rows, String>> {
    input.with(move |c| {
        let batch = codec::rv__batch(limit, || c.advance())?;
        c.pending = batch.p_pending;
        Ok(from_rows(batch.p_rows))
    })
}

pub fn rv_skip(input: Input, limit: u64) -> TaskFuture<Result<u64, String>> {
    input.with(move |c| codec::rv__skip(limit, || Ok(c.advance()?.is_some())))
}

pub fn rv_create_index(
    file: PathBuf,
    index: PathBuf,
    dialect: Dialect,
) -> TaskFuture<Result<(), String>> {
    Box::pin(async move {
        let output = rv_stage(index.clone()).await?;
        let sink = output.clone();
        worker(move || {
            let source = File::open(&file).map_err(|e| e.to_string())?;
            if let Ok(target) = index.canonicalize() {
                if file.canonicalize().map_err(|e| e.to_string())? == target {
                    return Err("CSV data and index must be different files".into());
                }
            }
            let mut reader = Records::new(source, dialect)?;
            sink.with_writer(|out| {
                let mut buf = BufWriter::new(out);
                create_index(&mut reader, &mut buf)?;
                buf.flush().map_err(|e| e.to_string())
            })
        })
        .await?;
        rv_commit(output).await
    })
}

struct Sink(Writer);
impl Write for Sink {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0
            .with_writer(|out| out.write_all(data).map_err(|e| e.to_string()))
            .map_err(io::Error::other)?;
        Ok(data.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0
            .with_writer(|out| out.flush().map_err(|e| e.to_string()))
            .map_err(io::Error::other)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Layout {
    Raw,
    Typed(TypeId),
}

struct Encoder {
    writer: BufWriter<Sink>,
    format: codec::rv__Encoder,
    headers: bool,
    layout: Option<Layout>,
}

impl Encoder {
    fn row(&mut self, fields: Fields) -> Result<(), String> {
        let (format, line) = codec::rv__append(self.format, fields)?;
        self.format = format;
        self.writer.write_all(&line).map_err(|e| e.to_string())
    }
}

#[derive(Clone)]
pub struct Output(Arc<Mutex<Option<Encoder>>>);

pub fn rv_writer(file: Option<PathBuf>, dialect: Dialect) -> TaskFuture<Result<Output, String>> {
    Box::pin(async move {
        let headers = dialect.p_headers;
        let format = codec::rv__encoder(dialect)?;
        let writer = match file {
            Some(p) => rv_stage(p).await?,
            None => rv_stdout().await,
        };
        Ok(Output(Arc::new(Mutex::new(Some(Encoder {
            writer: BufWriter::with_capacity(32768, Sink(writer)),
            format,
            headers,
            layout: None,
        })))))
    })
}

impl Output {
    fn with(
        self,
        layout: Layout,
        write: impl FnOnce(&mut Encoder, bool) -> Result<(), String> + Send + 'static,
    ) -> TaskFuture<Result<(), String>> {
        Box::pin(worker(move || {
            let mut state = self.0.lock().map_err(|e| e.to_string())?;
            let encoder = state.as_mut().ok_or("CSV output is closed")?;
            let result = match encoder.layout.replace(layout) {
                Some(existing) if existing != layout => {
                    Err("cannot change the CSV output schema".into())
                }
                previous => write(encoder, previous.is_none() && encoder.headers),
            };
            if result.is_err() {
                // Retire every alias after a failed write. No partial staged
                // file can be published by a subsequent finish().
                state.take();
            }
            result
        }))
    }
}

fn write_rows(output: Output, rows: Rows) -> TaskFuture<Result<(), String>> {
    output.with(Layout::Raw, move |writer, _| {
        for row in rows.into_vec() {
            writer.row(Fields::new(row.into_vec()))?;
        }
        Ok(())
    })
}

pub fn rv_write_record<T: Record + Send + 'static>(
    output: Output,
    record: T,
) -> TaskFuture<Result<(), String>> {
    output.with(Layout::Typed(TypeId::of::<T>()), move |writer, header| {
        if header {
            let names = codec::RvList::new(column_names::<T>());
            writer.row(codec::rv__labels(names))?;
        }
        writer.row(Fields::new(record.csv_fields()))
    })
}

pub fn rv_write(output: Output, row: Row) -> TaskFuture<Result<(), String>> {
    write_rows(output, RvList::new(vec![row]))
}

pub fn rv_write_many(output: Output, rows: Rows) -> TaskFuture<Result<(), String>> {
    write_rows(output, rows)
}

pub fn rv_finish(output: Output) -> TaskFuture<Result<(), String>> {
    Box::pin(async move {
        let sink = worker(move || {
            let writer = output
                .0
                .lock()
                .map_err(|e| e.to_string())?
                .take()
                .ok_or("CSV output is closed")?;
            writer.writer.into_inner().map_err(|e| e.to_string())
        })
        .await?;
        rv_commit(sink.0).await
    })
}

#[allow(unused, nonstandard_style)]
mod files {
    use super::host;
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/csv_file.rs"));
}

pub use files::{rv_next, rv_open, rv_open_flexible};
pub type Reader = files::rv_Reader;

mod host {
    use super::*;

    pub(super) async fn rv_open_text(file: PathBuf, dialect: Dialect) -> Result<Input, String> {
        worker(move || open(Some(file), dialect, None, false)).await
    }

    pub(super) async fn rv_next_fields(
        input: Input,
    ) -> Result<Option<(u64, u64, u64, Row)>, String> {
        input
            .with(|c| {
                let Some(fields) = c.advance()? else {
                    return Ok(None);
                };
                let pos = c.reader.position();
                Ok(Some((
                    pos.p_record,
                    pos.p_line,
                    pos.p_offset,
                    into_row(fields),
                )))
            })
            .await
    }

    pub(super) async fn rv_valid_prefix(field: Arc<[u8]>) -> u64 {
        std::str::from_utf8(&field)
            .err()
            .map_or(field.len(), |e| e.valid_up_to()) as u64
    }
}
