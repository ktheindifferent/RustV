// SPDX-License-Identifier: GPL-3.0-only
//! Buffered binary-safe CSV I/O and csv-index random access. The shared
//! handles serialize operations, and all device access runs off the executor.
use crate::csv_format::{Dialect, Row, Rows};
use crate::csv_typed::{check_header, decode_record, write_header, Record};
use crate::io::{rv_commit, rv_stage, rv_stdout, Writer};
use ::csv::{ByteRecord, Reader};
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::any::TypeId;
use std::cell::RefCell;
use std::fs::File;
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn fields(record: &ByteRecord) -> Row {
    RvList::new(record.iter().map(Arc::from).collect())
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

fn create_index(reader: &mut Reader<File>, out: &mut impl Write) -> Result<(), String> {
    let offset = |record: &ByteRecord| {
        record
            .position()
            .map(|p| p.byte())
            .ok_or_else(|| "missing CSV record position".to_owned())
    };
    let header = if reader.has_headers() {
        let row = reader.byte_headers().map_err(|e| e.to_string())?;
        if row.is_empty() {
            None
        } else {
            Some(offset(row)?)
        }
    } else {
        None
    };
    // Shared callbacks run serially on this worker and reuse the same row.
    let input = RefCell::new((reader, ByteRecord::new()));
    let output = RefCell::new(out);
    offsets::rv_create(
        header,
        || {
            let (reader, row) = &mut *input.borrow_mut();
            if !reader.read_byte_record(row).map_err(|e| e.to_string())? {
                return Ok(None);
            }
            offset(row).map(Some)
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
    reader: Reader<Source>,
    index: Option<Index>,
    pending: Option<String>,
    checked: Option<TypeId>,
}

impl Cursor {
    fn count(&self) -> Option<u64> {
        self.index.as_ref().map(|i| offsets::rv_rows(i.layout))
    }

    fn advance(&mut self, record: &mut ByteRecord) -> Result<bool, String> {
        if let Some(error) = self.pending.take() {
            return Err(error);
        }
        self.reader
            .read_byte_record(record)
            .map_err(|e| e.to_string())
    }

    fn seek(&mut self, row: u64) -> Result<(), String> {
        let index = self.index.as_mut().ok_or("CSV reader has no index")?;
        let entry = offsets::rv_entry(index.layout, row)?;
        let word = read_word(&mut *index.source, SeekFrom::Start(entry.p_offset))?;
        let size = self
            .reader
            .get_ref()
            .0
            .as_ref()
            .unwrap()
            .metadata()
            .map_err(|e| e.to_string())?
            .len();
        let mut pos = ::csv::Position::new();
        pos.set_byte(offsets::rv_position(word, size)?)
            .set_record(entry.p_record);
        self.reader.seek(pos).map_err(|e| e.to_string())?;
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

fn open(file: Option<PathBuf>, dialect: Dialect, index: Option<PathBuf>) -> Result<Input, String> {
    let source = file
        .map(|p| File::open(&p).map_err(|e| format!("failed to open {}: {e}", p.display())))
        .transpose()?;
    let reader = dialect.reader()?.from_reader(Source(source));
    let index = if let Some(path) = index {
        let file = File::open(path).map_err(|e| e.to_string())?;
        let metadata = file.metadata().map_err(|e| e.to_string())?;
        let input = reader
            .get_ref()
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
    Box::pin(worker(move || open(file, dialect, None)))
}

pub fn rv_indexed(
    file: PathBuf,
    index: PathBuf,
    dialect: Dialect,
) -> TaskFuture<Result<Input, String>> {
    Box::pin(worker(move || open(Some(file), dialect, Some(index))))
}

/// Build a temporary offset table only. The original file descriptor is
/// rewound and kept open for all subsequent reads.
pub fn rv_index_memory(file: PathBuf, dialect: Dialect) -> TaskFuture<Result<Input, String>> {
    Box::pin(worker(move || {
        let source = File::open(file).map_err(|e| e.to_string())?;
        let mut reader = dialect.reader()?.from_reader(source);
        let mut offsets = Vec::new();
        create_index(&mut reader, &mut offsets)?;
        let mut source = reader.into_inner();
        source.rewind().map_err(|e| e.to_string())?;
        let size = source.metadata().map_err(|e| e.to_string())?.len();
        let length = offsets.len() as u64;
        let index = Index::open(io::Cursor::new(offsets), length, size, dialect.p_headers)?;
        Ok(Input(Arc::new(Mutex::new(Cursor {
            reader: dialect.reader()?.from_reader(Source(Some(source))),
            index: Some(index),
            pending: None,
            checked: None,
        }))))
    }))
}

pub fn rv_lookup(input: Input, positions: RvList<u64>) -> TaskFuture<Result<Rows, String>> {
    input.with(move |c| {
        if positions.len() > 4096 {
            return Err("CSV lookup exceeds 4096 rows".into());
        }
        let mut record = ByteRecord::new();
        let mut rows = Vec::with_capacity(positions.len());
        let mut cost = 0usize;
        for position in positions.elements() {
            c.seek(position)?;
            if !c.advance(&mut record)? {
                return Err("CSV index refers to a missing record".into());
            }
            cost = cost
                .saturating_add(record.as_slice().len())
                .saturating_add(record.len().saturating_mul(32));
            if cost > 64 * 1024 * 1024 {
                return Err("CSV lookup exceeds 64 MiB, request fewer rows".into());
            }
            rows.push(fields(&record));
        }
        Ok(RvList::new(rows))
    })
}

pub fn rv_headers(input: Input) -> TaskFuture<Result<Row, String>> {
    input.with(|c| {
        c.reader
            .byte_headers()
            .map(fields)
            .map_err(|e| e.to_string())
    })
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
        let headers = c.reader.has_headers();
        if headers && c.checked != Some(TypeId::of::<T>()) {
            check_header::<T>(c.reader.byte_headers().map_err(|e| e.to_string())?)?;
            c.checked = Some(TypeId::of::<T>());
        }
        let mut record = ByteRecord::new();
        if !c.advance(&mut record)? {
            return Ok(None);
        }
        let header = headers
            .then(|| c.reader.byte_headers())
            .transpose()
            .map_err(|e| e.to_string())?;
        decode_record(&record, header).map(Some)
    })
}

pub fn rv_read(input: Input) -> TaskFuture<Result<Option<Row>, String>> {
    input.with(|c| {
        let mut record = ByteRecord::new();
        Ok(c.advance(&mut record)?.then(|| fields(&record)))
    })
}

pub fn rv_read_many(input: Input, limit: u64) -> TaskFuture<Result<Rows, String>> {
    input.with(move |c| {
        if !(1..=65536).contains(&limit) {
            return Err("CSV batch must contain 1 to 65536 rows".into());
        }
        let mut record = ByteRecord::new();
        let mut rows = Vec::new();
        let mut bytes = 0usize;
        for _ in 0..limit {
            match c.advance(&mut record) {
                Ok(false) => break,
                Ok(true) => {
                    bytes = bytes
                        .saturating_add(record.as_slice().len())
                        .saturating_add(record.len());
                    rows.push(fields(&record));
                    if bytes >= 4 * 1024 * 1024 {
                        break;
                    }
                }
                Err(e) if rows.is_empty() => return Err(e),
                Err(e) => {
                    // Consume the valid prefix before reporting the next error.
                    c.pending = Some(e);
                    break;
                }
            }
        }
        Ok(RvList::new(rows))
    })
}

pub fn rv_skip(input: Input, limit: u64) -> TaskFuture<Result<u64, String>> {
    input.with(move |c| {
        let mut record = ByteRecord::new();
        let mut count = 0u64;
        while count < limit && c.advance(&mut record)? {
            count += 1;
        }
        Ok(count)
    })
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
            let mut reader = dialect.reader()?.from_reader(source);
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
    writer: ::csv::Writer<Sink>,
    headers: bool,
    layout: Option<Layout>,
}

#[derive(Clone)]
pub struct Output(Arc<Mutex<Option<Encoder>>>);

pub fn rv_writer(file: Option<PathBuf>, dialect: Dialect) -> TaskFuture<Result<Output, String>> {
    Box::pin(async move {
        let mut spec = dialect.writer()?;
        spec.has_headers(false);
        let writer = match file {
            Some(p) => rv_stage(p).await?,
            None => rv_stdout().await,
        };
        Ok(Output(Arc::new(Mutex::new(Some(Encoder {
            writer: spec.from_writer(Sink(writer)),
            headers: dialect.p_headers,
            layout: None,
        })))))
    })
}

impl Output {
    fn with(
        self,
        layout: Layout,
        write: impl FnOnce(&mut ::csv::Writer<Sink>, bool) -> Result<(), String> + Send + 'static,
    ) -> TaskFuture<Result<(), String>> {
        Box::pin(worker(move || {
            let mut state = self.0.lock().map_err(|e| e.to_string())?;
            let encoder = state.as_mut().ok_or("CSV output is closed")?;
            let result = match encoder.layout.replace(layout) {
                Some(existing) if existing != layout => {
                    Err("cannot change the CSV output schema".into())
                }
                previous => write(&mut encoder.writer, previous.is_none() && encoder.headers),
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
        for row in rows.elements() {
            writer
                .write_record(row.elements())
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })
}

pub fn rv_write_record<T: Record + serde::Serialize + Send + 'static>(
    output: Output,
    record: T,
) -> TaskFuture<Result<(), String>> {
    output.with(Layout::Typed(TypeId::of::<T>()), move |writer, header| {
        if header {
            write_header::<T, _>(writer)?;
        }
        writer.serialize(record).map_err(|e| e.to_string())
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
