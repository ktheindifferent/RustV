// SPDX-License-Identifier: GPL-3.0-only
//! Buffered binary-safe CSV I/O and csv-index random access. The shared
//! handles serialize operations, and all device access runs off the executor.
use crate::csv_format::{codec, from_rows, Dialect, Row, Rows};
use crate::csv_typed::{column_names, decode_record, schema, Record};
use crate::io::Writer;
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::any::TypeId;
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

    fn headers(&mut self) -> Result<Fields, String> {
        let (next, result) =
            codec::rv_headers(self.cursor.clone(), || read_block(&mut self.source));
        self.cursor = next;
        result
    }

    fn next(&mut self) -> Result<Option<Fields>, String> {
        let (next, result) = codec::rv_read(self.cursor.clone(), || read_block(&mut self.source));
        self.cursor = next;
        result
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
    RvList::from_shared(fields.into_shared())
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

mod index_format {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/csv_index.rs"));
}
use index_format::rustv as offsets;

struct Index {
    source: Option<File>,
    layout: offsets::rv__Index,
}

fn read_word(file: &mut File, at: SeekFrom) -> Result<offsets::rv_Word, String> {
    let mut word = [0; 8];
    file.seek(at)
        .and_then(|_| file.read_exact(&mut word))
        .map_err(|e| e.to_string())?;
    Ok(offsets::RvArray(word))
}

impl Records<File> {
    fn header_offset(&mut self) -> Result<Option<u64>, String> {
        if self.has_headers() && !self.headers()?.as_slice().is_empty() {
            Ok(Some(self.position().p_offset))
        } else {
            Ok(None)
        }
    }

    fn next_offset(&mut self) -> Result<Option<u64>, String> {
        Ok(self.next()?.map(|_| self.position().p_offset))
    }
}

fn create_index(reader: &mut Records<File>, out: &mut impl Write) -> Result<(), String> {
    offsets::rv__create(
        reader.header_offset()?,
        || reader.next_offset(),
        |word| out.write_all(&word.0).map_err(|e| e.to_string()),
    )
}

struct Cursor {
    reader: Records<Source>,
    index: Option<Index>,
    checked: Option<(TypeId, codec::rv__Layout)>,
}

impl Cursor {
    fn layout(&self) -> Option<offsets::rv__Index> {
        self.index.as_ref().map(|i| i.layout.clone())
    }

    fn count(&self) -> Option<u64> {
        offsets::rv_index_count(self.layout())
    }

    fn seek(&mut self, row: u64) -> Result<(), String> {
        let layout = self.layout();
        let mut source = self.index.as_mut().and_then(|i| i.source.as_mut());
        let data = self.reader.source.0.as_ref();
        let entry = offsets::rv_seek(
            layout,
            row,
            |at| {
                read_word(
                    source.as_deref_mut().ok_or("CSV reader has no index")?,
                    SeekFrom::Start(at),
                )
            },
            || {
                data.ok_or("Cannot use <stdin> with indexes")?
                    .metadata()
                    .map(|m| m.len())
                    .map_err(|e| e.to_string())
            },
        )?;
        self.reader.seek(entry.p_offset, entry.p_record)
    }
}

#[derive(Clone)]
pub struct Input(Arc<Mutex<Cursor>>);

impl Input {
    fn new(reader: Records<Source>, index: Option<Index>) -> Self {
        Self(Arc::new(Mutex::new(Cursor {
            reader,
            index,
            checked: None,
        })))
    }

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
    file: PathBuf,
    dialect: Dialect,
    index: Option<PathBuf>,
    show_path: bool,
) -> Result<Input, String> {
    let source = File::open(&file).map_err(|e| {
        if show_path {
            format!("failed to open {}: {e}", file.display())
        } else {
            e.to_string()
        }
    })?;
    let reader = Records::new(Source(Some(source)), dialect)?;
    let index = if let Some(path) = index {
        let mut file = File::open(path).map_err(|e| e.to_string())?;
        let metadata = file.metadata().map_err(|e| e.to_string())?;
        let input = reader
            .source
            .0
            .as_ref()
            .ok_or("Cannot use <stdin> with indexes")?;
        let data = input.metadata().map_err(|e| e.to_string())?;
        let layout = offsets::rv_indexed(
            modified(&data)?,
            modified(&metadata)?,
            metadata.len(),
            data.len(),
            reader.has_headers(),
            || read_word(&mut file, SeekFrom::End(-8)),
        )?;
        Some(Index {
            source: Some(file),
            layout,
        })
    } else {
        None
    };
    Ok(Input::new(reader, index))
}

pub fn rv_reader(file: Option<PathBuf>, dialect: Dialect) -> TaskFuture<Result<Input, String>> {
    Box::pin(files::rv_reader(file, dialect))
}

pub fn rv_indexed(
    file: PathBuf,
    index: PathBuf,
    dialect: Dialect,
) -> TaskFuture<Result<Input, String>> {
    Box::pin(worker(move || open(file, dialect, Some(index), true)))
}

/// Build a temporary offset table only. The original file descriptor is
/// rewound and kept open for all subsequent reads.
pub fn rv_index_memory(file: PathBuf, dialect: Dialect) -> TaskFuture<Result<Input, String>> {
    Box::pin(worker(move || {
        let source = File::open(file).map_err(|e| e.to_string())?;
        let mut reader = Records::new(source, dialect.clone())?;
        let layout =
            offsets::rv_index_memory(reader.has_headers(), reader.header_offset()?, || {
                reader.next_offset()
            })?;
        let mut source = reader.source;
        source.rewind().map_err(|e| e.to_string())?;
        let size = source.metadata().map_err(|e| e.to_string())?.len();
        let index = Index {
            source: None,
            layout: offsets::rv__verify(layout, size)?,
        };
        Ok(Input::new(
            Records::new(Source(Some(source)), dialect)?,
            Some(index),
        ))
    }))
}

pub fn rv_lookup(input: Input, positions: RvList<u64>) -> TaskFuture<Result<Rows, String>> {
    input.with(move |c| {
        codec::rv_lookup(codec::RvList::from_shared(positions.into_shared()), |position| {
            c.seek(position)?;
            c.reader.next()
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

pub fn rv_read_record<T: Record + Send + 'static>(
    input: Input,
) -> TaskFuture<Result<Option<T>, String>> {
    input.with(|c| {
        let id = TypeId::of::<T>();
        let cached = c.checked.as_ref().and_then(|(previous, layout)| {
            (*previous == id).then(|| layout.clone())
        });
        let reader = &mut c.reader;
        let (next, layout, result) = codec::rv_read_record(
            reader.cursor.clone(),
            cached,
            schema::<T>,
            || read_block(&mut reader.source),
        );
        reader.cursor = next;
        if let Some(checked) = layout {
            c.checked = Some((id, checked));
        }
        result?.map(decode_record::<T>).transpose()
    })
}

pub fn rv_read(input: Input) -> TaskFuture<Result<Option<Row>, String>> {
    input.with(|c| Ok(c.reader.next()?.map(into_row)))
}

pub fn rv_read_many(input: Input, limit: u64) -> TaskFuture<Result<Rows, String>> {
    input.with(move |c| {
        let reader = &mut c.reader;
        let (next, batch) = codec::rv_read_many(reader.cursor.clone(), limit, || {
            read_block(&mut reader.source)
        });
        reader.cursor = next;
        batch.map(from_rows)
    })
}

pub fn rv_skip(input: Input, limit: u64) -> TaskFuture<Result<u64, String>> {
    input.with(move |c| {
        let reader = &mut c.reader;
        let (next, count) = codec::rv_skip(reader.cursor.clone(), limit, || {
            read_block(&mut reader.source)
        });
        reader.cursor = next;
        count
    })
}

pub fn rv_create_index(
    file: PathBuf,
    index: PathBuf,
    dialect: Dialect,
) -> TaskFuture<Result<(), String>> {
    Box::pin(files::rv_create_index(file, index, dialect))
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
    layout: Option<Layout>,
}

fn send(writer: &mut BufWriter<Sink>) -> impl FnMut(Arc<[u8]>) -> Result<(), String> + '_ {
    |line| writer.write_all(&line).map_err(|e| e.to_string())
}

#[derive(Clone)]
pub struct Output(Arc<Mutex<Option<Encoder>>>);

pub fn rv_writer(file: Option<PathBuf>, dialect: Dialect) -> TaskFuture<Result<Output, String>> {
    Box::pin(files::rv_writer(file, dialect))
}

impl Output {
    fn with(
        self,
        layout: Layout,
        write: impl FnOnce(
                codec::rv__Encoder,
                Option<bool>,
                &mut BufWriter<Sink>,
            ) -> Result<codec::rv__Encoder, String>
            + Send
            + 'static,
    ) -> TaskFuture<Result<(), String>> {
        Box::pin(worker(move || {
            let mut state = self.0.lock().map_err(|e| e.to_string())?;
            let encoder = state.as_mut().ok_or("CSV output is closed")?;
            let same = encoder.layout.replace(layout).map(|old| old == layout);
            match write(encoder.format, same, &mut encoder.writer) {
                Ok(next) => {
                    encoder.format = next;
                    Ok(())
                }
                Err(error) => {
                    // Every alias must see a closed writer after a failed batch.
                    state.take();
                    Err(error)
                }
            }
        }))
    }
}

pub fn rv_write_record<T: Record + Send + 'static>(
    output: Output,
    record: T,
) -> TaskFuture<Result<(), String>> {
    output.with(
        Layout::Typed(TypeId::of::<T>()),
        move |format, same, out| {
            codec::rv_write_record(
                format,
                same,
                column_names::<T>,
                || Fields::new(record.csv_fields()),
                send(out),
            )
        },
    )
}

pub fn rv_write(output: Output, row: Row) -> TaskFuture<Result<(), String>> {
    output.with(Layout::Raw, move |format, same, out| {
        codec::rv_write(
            format,
            same,
            Fields::from_shared(row.into_shared()),
            send(out),
        )
    })
}

pub fn rv_write_many(output: Output, rows: Rows) -> TaskFuture<Result<(), String>> {
    output.with(Layout::Raw, move |format, same, out| {
        let rows = rows.as_slice();
        codec::rv_write_many(
            format,
            same,
            rows.len() as u64,
            |i| Fields::from_shared(rows[i as usize].clone().into_shared()),
            send(out),
        )
    })
}

pub fn rv_finish(output: Output) -> TaskFuture<Result<(), String>> {
    Box::pin(files::rv_finish(output))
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

    pub(super) async fn rv_start_output(
        dialect: Dialect,
        acquire: impl AsyncFnOnce() -> Result<Writer, String>,
    ) -> Result<Output, String> {
        let format = codec::rv__encoder(dialect)?;
        let writer = acquire().await?;
        Ok(Output(Arc::new(Mutex::new(Some(Encoder {
            writer: BufWriter::with_capacity(32768, Sink(writer)),
            format,
            layout: None,
        })))))
    }

    pub(super) async fn rv_drain_output(output: Output) -> Result<Writer, String> {
        worker(move || {
            let encoder = output
                .0
                .lock()
                .map_err(|e| e.to_string())?
                .take()
                .ok_or("CSV output is closed")?;
            encoder
                .writer
                .into_inner()
                .map(|sink| sink.0)
                .map_err(|e| e.to_string())
        })
        .await
    }

    pub(super) async fn rv_fill_index(
        file: PathBuf,
        index: PathBuf,
        dialect: Dialect,
        output: Writer,
    ) -> Result<(), String> {
        worker(move || {
            let source = File::open(&file).map_err(|e| e.to_string())?;
            if let Ok(target) = index.canonicalize() {
                if file.canonicalize().map_err(|e| e.to_string())? == target {
                    return Err("CSV data and index must be different files".into());
                }
            }
            let mut reader = Records::new(source, dialect)?;
            output.with_writer(|out| {
                let mut buf = BufWriter::new(out);
                create_index(&mut reader, &mut buf)?;
                buf.flush().map_err(|e| e.to_string())
            })
        })
        .await
    }

    pub(super) async fn rv_open_file(
        file: PathBuf,
        dialect: Dialect,
        show_path: bool,
    ) -> Result<Input, String> {
        worker(move || open(file, dialect, None, show_path)).await
    }

    pub(super) async fn rv_standard_input(dialect: Dialect) -> Result<Input, String> {
        Ok(Input::new(Records::new(Source(None), dialect)?, None))
    }

    pub(super) async fn rv_next_fields(
        input: Input,
    ) -> Result<Option<(u64, u64, u64, Row)>, String> {
        input
            .with(|c| {
                let Some(fields) = c.reader.next()? else {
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
