// SPDX-License-Identifier: GPL-3.0-only
//! Queue interleaved PCM16 to WinMM. No callback crosses into Rust.
//! An unprepare that reports STILLPLAYING leaves the allocation pinned.
use super::{CAPACITY, SLOTS};
use std::{ffi::c_void, mem::size_of, ptr};

#[repr(C, packed)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    byte_rate: u32,
    align: u16,
    bits: u16,
    extra: u16,
}

#[repr(C, packed)]
struct Header {
    data: *mut i16,
    length: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut Header,
    reserved: usize,
}

type Handle = *mut c_void;
const HEADER: u32 = size_of::<Header>() as u32;
const BAD_FORMAT: u32 = 32;
const STILL_PLAYING: u32 = 33;

#[cfg_attr(windows, link(name = "winmm"))]
unsafe extern "system" {
    fn waveOutGetNumDevs() -> u32;
    fn waveOutOpen(
        h: *mut Handle,
        id: u32,
        fmt: *const Format,
        callback: usize,
        user: usize,
        flags: u32,
    ) -> u32;
    fn waveOutPrepareHeader(h: Handle, header: *mut Header, size: u32) -> u32;
    fn waveOutWrite(h: Handle, header: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(h: Handle, header: *mut Header, size: u32) -> u32;
    fn waveOutReset(h: Handle) -> u32;
    fn waveOutClose(h: Handle) -> u32;
}

fn checked(code: u32) -> Result<(), String> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!("Windows audio output error {code}"))
    }
}

pub fn alternatives() -> Vec<String> {
    // No arguments or pointers. Identifiers are consecutive from zero.
    (0..unsafe { waveOutGetNumDevs() })
        .map(|id| id.to_string())
        .collect()
}

struct Block {
    header: Header,
    samples: [i16; CAPACITY],
}

pub struct Stream {
    handle: Handle,
    pending: [*mut Block; SLOTS],
}

impl Stream {
    pub fn open(name: &str, channels: usize, rate: u32) -> Result<Option<Self>, String> {
        let id = if name.is_empty() {
            u32::MAX
        } else {
            name.parse().map_err(|_| "invalid audio device id")?
        };
        let fmt = Format {
            tag: 1,
            channels: channels as u16,
            rate,
            byte_rate: rate * channels as u32 * 2,
            align: channels as u16 * 2,
            bits: 16,
            extra: 0,
        };
        let mut handle = ptr::null_mut();
        // WAVE_MAPPER selects the default device. The format is borrowed
        // only by this call and CALLBACK_NULL retains no Rust state.
        let code = unsafe { waveOutOpen(&mut handle, id, &fmt, 0, 0, 0) };
        if code == BAD_FORMAT {
            return Ok(None);
        }
        checked(code)?;
        Ok(Some(Self {
            handle,
            pending: [ptr::null_mut(); SLOTS],
        }))
    }

    fn release(&mut self, slot: usize) -> Result<bool, String> {
        let block = self.pending[slot];
        if block.is_null() {
            return Ok(true);
        }
        // The owner never moves or reads the header while WinMM has it.
        // Only a successful unprepare returns ownership of both buffers.
        unsafe {
            let code = waveOutUnprepareHeader(self.handle, &raw mut (*block).header, HEADER);
            if code == STILL_PLAYING {
                return Ok(false);
            }
            checked(code)?;
            self.pending[slot] = ptr::null_mut();
            drop(Box::from_raw(block));
        }
        Ok(true)
    }

    pub fn submit(&mut self, slot: usize, data: &[i16]) -> Result<usize, String> {
        if !self.release(slot)? {
            return Ok(0);
        }
        let header = Header {
            data: ptr::null_mut(),
            length: std::mem::size_of_val(data) as u32,
            recorded: 0,
            user: 0,
            flags: 0,
            loops: 0,
            next: ptr::null_mut(),
            reserved: 0,
        };
        let mut storage = Box::new(Block {
            header,
            samples: [0; CAPACITY],
        });
        storage.samples[..data.len()].copy_from_slice(data);
        let block = Box::into_raw(storage);
        // Both header and samples survive the asynchronous write. Register the
        // slot as soon as preparation succeeds, even if writing fails.
        unsafe {
            let header = &raw mut (*block).header;
            (*header).data = (&raw mut (*block).samples).cast::<i16>();
            let code = waveOutPrepareHeader(self.handle, header, HEADER);
            if code != 0 {
                drop(Box::from_raw(block));
                return Err(format!("could not prepare Windows audio buffer ({code})"));
            }
            self.pending[slot] = block;
            checked(waveOutWrite(self.handle, header, HEADER))?;
        }
        Ok(data.len())
    }

    pub fn drain(&mut self) -> Result<bool, String> {
        for slot in 0..SLOTS {
            if !self.release(slot)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        // Cancel on early return. A driver that refuses to unprepare a
        // block may still reference it, so release only returned blocks.
        unsafe {
            waveOutReset(self.handle);
        }
        for i in 0..SLOTS {
            let _ = self.release(i);
        }
        unsafe {
            waveOutClose(self.handle);
        }
    }
}
