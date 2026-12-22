// SPDX-License-Identifier: GPL-3.0-only
//! File publication and Zstandard compression for the RustV tar writer.
use rustv_std::{prelude::TaskFuture, worker};
use std::{path::PathBuf, sync::Arc};

mod host {
    use super::rustv::RvList;
    use std::{
        fs::File,
        io::Write,
        path::{Path, PathBuf},
        sync::{Arc, Mutex},
    };
    use tempfile::NamedTempFile;

    pub(crate) struct Output {
        encoder: zstd::stream::write::Encoder<'static, NamedTempFile>,
        destination: PathBuf,
    }

    pub(crate) type Handle = Arc<Mutex<Option<Output>>>;

    pub(super) fn rv_zeroes(count: u64) -> Arc<[u8]> {
        vec![0; count as usize].into()
    }

    pub(super) fn rv_text_data(value: String) -> Arc<[u8]> {
        value.into_bytes().into()
    }

    pub(super) fn rv_windows() -> bool {
        cfg!(windows)
    }

    fn parent(path: &Path) -> &Path {
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    }

    pub(super) fn rv_stage(destination: PathBuf, mode: u64) -> Result<Handle, String> {
        if destination.file_name().is_none() {
            return Err("archive output must name a file".into());
        }
        let dir = parent(&destination);
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let tmp = crate::output_file::temporary(dir, mode).map_err(|e| e.to_string())?;
        let encoder = zstd::stream::write::Encoder::new(tmp, 3).map_err(|e| e.to_string())?;
        Ok(Arc::new(Mutex::new(Some(Output {
            encoder,
            destination,
        }))))
    }

    pub(super) fn rv_append(
        writer: Handle,
        name: String,
        parts: Result<RvList<Arc<[u8]>>, String>,
    ) -> Result<(), String> {
        let mut slot = writer.lock().map_err(|_| "archive unavailable")?;
        let output = slot.as_mut().ok_or("archive already closed")?;
        let result = parts.and_then(|parts| {
            for part in parts.into_vec() {
                output.encoder.write_all(&part).map_err(|e| e.to_string())?;
            }
            Ok(())
        });
        if result.is_err() {
            slot.take();
        }
        result.map_err(|e| format!("cannot append {name}: {e}"))
    }

    pub(super) fn rv_publish(writer: Handle, end: Arc<[u8]>) -> Result<(), String> {
        let mut output = writer
            .lock()
            .map_err(|_| "archive unavailable")?
            .take()
            .ok_or("archive already closed")?;
        output.encoder.write_all(&end).map_err(|e| e.to_string())?;
        let file = output.encoder.finish().map_err(|e| e.to_string())?;
        file.as_file().sync_all().map_err(|e| e.to_string())?;
        file.persist(&output.destination)
            .map_err(|e| e.to_string())?;
        #[cfg(unix)]
        File::open(parent(&output.destination))
            .and_then(|d| d.sync_all())
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/archive.rs"));
pub type Writer = rustv::rv_Writer;

pub fn rv_create(destination: PathBuf) -> TaskFuture<Result<Writer, String>> {
    Box::pin(worker(move || rustv::rv_create(destination)))
}

pub fn rv_create_with_mode(destination: PathBuf, mode: u64) -> TaskFuture<Result<Writer, String>> {
    Box::pin(worker(move || {
        rustv::rv_create_with_mode(destination, mode)
    }))
}

pub fn rv_file(
    writer: Writer,
    name: String,
    data: Arc<[u8]>,
    mode: u64,
) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || rustv::rv_file(writer, name, data, mode)))
}

pub fn rv_link(writer: Writer, name: String, target: String) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || rustv::rv_link(writer, name, target)))
}

pub fn rv_finish(writer: Writer) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || rustv::rv_finish(writer)))
}
