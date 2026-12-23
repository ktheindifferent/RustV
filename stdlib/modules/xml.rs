// SPDX-License-Identifier: GPL-3.0-only
//! File ownership, blocking I/O and text conversion for the XML cursor.
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::path::PathBuf;

mod host {
    use super::rustv::{rv_Item, rv__Reader};
    use std::fs;
    use std::io::{self, Read};
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    type Block = Arc<[u8]>;
    pub(crate) type File = Arc<fs::File>;
    pub(crate) type Handle = Arc<Mutex<Input>>;

    pub(crate) struct Input {
        cursor: Option<rv__Reader>,
        file: File,
    }

    pub(super) fn rv_text_data(input: String) -> Block {
        input.into_bytes().into()
    }

    pub(super) fn rv_literal(data: Block) -> Result<String, String> {
        std::str::from_utf8(&data)
            .map(str::to_owned)
            .map_err(|e| e.to_string())
    }

    pub(super) fn rv_block(file: File) -> Result<Block, String> {
        let mut buffer = [0; 32768];
        loop {
            match (&*file).read(&mut buffer) {
                Ok(size) => return Ok(Arc::from(&buffer[..size])),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(format!("I/O error: {e}")),
            }
        }
    }

    pub(super) fn rv_source(path: PathBuf, cursor: rv__Reader) -> Result<Handle, String> {
        let file = fs::File::open(path).map_err(|e| format!("I/O error: {e}"))?;
        Ok(Arc::new(Mutex::new(Input {
            cursor: Some(cursor),
            file: Arc::new(file),
        })))
    }

    pub(super) fn rv_with_reader(
        handle: Handle,
        read: impl Fn(rv__Reader, File) -> rv__Reader,
    ) -> Result<Option<rv_Item>, String> {
        let mut input = handle.lock().map_err(|_| "XML reader unavailable")?;
        // Transfer the open-tag stack so a push doesn't copy every ancestor.
        let cursor = input.cursor.take().ok_or("XML reader unavailable")?;
        let mut next = read(cursor, input.file.clone());
        let result = std::mem::replace(&mut next.p_event, Ok(None));
        input.cursor = Some(next);
        result
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/xml.rs"));
pub type Stream = rustv::rv_Stream;
pub type Item = rustv::rv_Item;

pub fn rv_open(path: PathBuf) -> TaskFuture<Result<Stream, String>> {
    Box::pin(worker(move || rustv::rv_open(path)))
}

pub fn rv_next(stream: Stream) -> TaskFuture<Result<Option<Item>, String>> {
    Box::pin(worker(move || rustv::rv_next(stream)))
}

pub fn rv_elements(input: String) -> TaskFuture<Result<RvList<String>, String>> {
    Box::pin(async move {
        rustv::rv_elements(input).map(|names| RvList::from_shared(names.into_shared()))
    })
}
