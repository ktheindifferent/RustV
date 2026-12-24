// SPDX-License-Identifier: GPL-3.0-only
//! Ownership for RustV-SDL byte cursors. The RustV implementation
//! handles position arithmetic, capacity growth and byte order on every target.
use super::{policy as rv, Arc};
use rv::native::{Buffer, View};
use std::sync::{Mutex, MutexGuard};

pub(super) const LIMIT: usize = if cfg!(target_family = "wasm") {
    8 * 1024 * 1024
} else {
    32 * 1024 * 1024
};

// A web instance can hold many handles. Charge the actual backing storage,
// including unused space in growable files, once per allocation.
#[cfg(target_family = "wasm")]
mod budget {
    use std::sync::Mutex;

    static USED: Mutex<usize> = Mutex::new(0);
    const LIMIT: usize = 24 * 1024 * 1024;

    pub(super) fn reserve(bytes: usize) -> Result<(), String> {
        let mut used = USED.lock().unwrap_or_else(|poison| poison.into_inner());
        if bytes > LIMIT - *used {
            return Err("memory streams exceed the 24 MiB web storage limit".into());
        }
        *used += bytes;
        Ok(())
    }

    pub(super) fn release(bytes: usize) {
        *USED.lock().unwrap_or_else(|poison| poison.into_inner()) -= bytes;
    }
}

struct Memory {
    data: Vec<u8>,
    cursor: rv::rv__Cursor,
}

#[cfg(target_family = "wasm")]
impl Drop for Memory {
    fn drop(&mut self) {
        budget::release(self.data.len());
    }
}

/// Copies share one file and cursor. No operation holds a lock across an await.
#[derive(Clone)]
pub struct Stream(Arc<Mutex<Memory>>);

impl Memory {
    fn allocate(&mut self, size: usize) -> Result<(), String> {
        let extra = size - self.data.len();
        if extra == 0 {
            return Ok(());
        }
        #[cfg(target_family = "wasm")]
        budget::reserve(extra)?;
        if self.data.try_reserve_exact(extra).is_err() {
            #[cfg(target_family = "wasm")]
            budget::release(extra);
            return Err("could not allocate memory stream".into());
        }
        self.data.resize(size, 0);
        Ok(())
    }

    fn write(&mut self, data: &[u8], exact: bool) -> Result<u64, String> {
        let size = rv::rv__space_for(
            self.cursor,
            self.data.len() as u64,
            data.len() as u64,
            exact,
        )?;
        self.allocate(size as usize)?;
        let step = rv::rv_write_bytes(
            self.cursor,
            Buffer::new(&mut self.data),
            View::Read(data),
            exact,
        )?;
        self.cursor.p_position = step.p_position;
        self.cursor.p_length = step.p_length;
        Ok(step.p_count)
    }
}

impl Stream {
    pub(crate) fn writer(limit: usize) -> Self {
        let cursor = rv::rv_writer(limit.min(LIMIT) as u64);
        Self(Arc::new(Mutex::new(Memory {
            data: Vec::new(),
            cursor,
        })))
    }

    pub(crate) fn open(data: &[u8], mode: &str, limit: usize) -> Result<Self, String> {
        let cursor = rv::rv_memory(data.len() as u64, mode.to_owned(), limit.min(LIMIT) as u64)?;
        let mut file = Memory {
            data: Vec::new(),
            cursor,
        };
        file.allocate(data.len())?;
        file.data.copy_from_slice(data);
        Ok(Self(Arc::new(Mutex::new(file))))
    }

    fn lock(&self) -> MutexGuard<'_, Memory> {
        self.0.lock().unwrap_or_else(|poison| poison.into_inner())
    }

    pub(super) fn tell(&self) -> u64 {
        rv::rv_tell(self.lock().cursor)
    }

    pub(super) fn size(&self) -> u64 {
        rv::rv_stream_size(self.lock().cursor)
    }

    pub(super) fn seek(&self, offset: i64, origin: String) -> Result<u64, String> {
        let mut file = self.lock();
        let next = rv::rv_seek(file.cursor, offset, origin)?;
        file.cursor.p_position = next;
        Ok(next)
    }

    pub(super) fn contents(&self) -> Arc<[u8]> {
        let file = self.lock();
        rv::rv_contents(file.cursor, View::Read(&file.data))
    }

    pub(super) fn read(&self, count: u64) -> Arc<[u8]> {
        let mut file = self.lock();
        let (data, next) = rv::rv_read_bytes(file.cursor, View::Read(&file.data), count);
        file.cursor.p_position = next;
        data
    }

    pub(super) fn read_exact(&self, count: u64) -> Result<Arc<[u8]>, String> {
        let mut file = self.lock();
        let (data, next) = rv::rv_read_exact(file.cursor, View::Read(&file.data), count)?;
        file.cursor.p_position = next;
        Ok(data)
    }

    pub(super) fn write(&self, data: &[u8]) -> Result<u64, String> {
        self.lock().write(data, false)
    }

    pub(super) fn read_uint(&self, format: String) -> Result<u64, String> {
        let mut file = self.lock();
        let (value, next) = rv::rv_read_uint(file.cursor, View::Read(&file.data), format)?;
        file.cursor.p_position = next;
        Ok(value)
    }

    pub(super) fn read_int(&self, format: String) -> Result<i64, String> {
        let mut file = self.lock();
        let (value, next) = rv::rv_read_int(file.cursor, View::Read(&file.data), format)?;
        file.cursor.p_position = next;
        Ok(value)
    }

    pub(super) fn write_uint(&self, format: String, value: u64) -> Result<(), String> {
        let mut word = [0; 8];
        let size = rv::rv_write_uint(format, value, Buffer::new(&mut word))?;
        self.lock().write(&word[..size as usize], true)?;
        Ok(())
    }

    pub(super) fn write_int(&self, format: String, value: i64) -> Result<(), String> {
        let mut word = [0; 8];
        let size = rv::rv_write_int(format, value, Buffer::new(&mut word))?;
        self.lock().write(&word[..size as usize], true)?;
        Ok(())
    }
}
