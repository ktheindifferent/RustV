// SPDX-License-Identifier: GPL-3.0-only
//! Bounded Read and Write adapters for the RustV Zstandard kernels. Keep
//! borrowed output files usable and return the sink only after the final
//! block has been written. The caller owns publication and durability.
use std::io::{self, Read, Write};

include!(concat!(env!("RUSTV_CORE_DIR"), "/zstandard.rs"));

fn invalid(code: u64) -> io::Error {
    let reason = match code {
        1 => "invalid Zstandard magic",
        2 => "invalid Zstandard frame header",
        3 => "Zstandard frame requires a dictionary",
        4 => "Zstandard window exceeds size limit",
        5 => "invalid Zstandard block",
        6 => "Zstandard content length mismatch",
        7 => "Zstandard checksum mismatch",
        _ => "invalid Zstandard buffer size",
    };
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

pub(crate) struct Encoder<W> {
    sink: W,
    level: u64,
    work: Vec<u8>,
    input: Vec<u8>,
    output: Vec<u8>,
}

impl<W: Write> Encoder<W> {
    pub(crate) fn new(mut sink: W, level: u64) -> io::Result<Self> {
        let block = rustv::rv_zstd_block_size() as usize;
        let mut work = vec![0; rustv::rv_zstd_encode_space() as usize];
        let mut output = vec![0; block + 6];
        let head = rustv::rv_zstd_header(&mut output) as usize;
        if head == 0 || !rustv::rv_zstd_encode_init(&mut work) {
            return Err(invalid(8));
        }
        sink.write_all(&output[..head])?;
        Ok(Self {
            sink,
            level,
            work,
            input: Vec::with_capacity(block),
            output,
        })
    }

    fn block(&mut self, last: bool) -> io::Result<()> {
        let size = rustv::rv_zstd_encode_block(
            &self.input,
            &mut self.output,
            &mut self.work,
            self.level,
            last,
        ) as usize;
        if size == 0 {
            return Err(invalid(8));
        }
        self.sink.write_all(&self.output[..size])?;
        self.input.clear();
        Ok(())
    }

    pub(crate) fn finish(mut self) -> io::Result<W> {
        self.block(true)?;
        Ok(self.sink)
    }
}

impl<W: Write> Write for Encoder<W> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.is_empty() {
            return Ok(0);
        }
        let block = rustv::rv_zstd_block_size() as usize;
        if self.input.len() == block {
            self.block(false)?;
        }
        let n = data.len().min(block - self.input.len());
        self.input.extend_from_slice(&data[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        if !self.input.is_empty() {
            self.block(false)?;
        }
        self.sink.flush()
    }
}

pub(crate) struct Decoder<R> {
    source: R,
    max_log: u64,
    next: rustv::rv_ZstdStep,
    cursor: usize,
    input: Vec<u8>,
    output: Vec<u8>,
    work: Vec<u8>,
    history: Vec<u8>,
}

impl<R: Read> Decoder<R> {
    pub(crate) fn new(source: R, max_log: u64) -> Self {
        let block = rustv::rv_zstd_block_size() as usize;
        let mut work = vec![0; rustv::rv_zstd_decode_space() as usize];
        Self {
            source,
            max_log,
            next: rustv::rv_zstd_begin(&mut work),
            cursor: 0,
            input: vec![0; block],
            output: vec![0; block],
            work,
            history: Vec::new(),
        }
    }

    fn advance(&mut self) -> io::Result<bool> {
        if self.next.p_error != 0 {
            return Err(invalid(self.next.p_error));
        }
        let skip = self.next.p_skip;
        if skip > 0 {
            let read = io::copy(&mut self.source.by_ref().take(skip), &mut io::sink())?;
            if read != skip {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            self.next.p_skip = 0;
        }
        let input = &mut self.input[..self.next.p_need as usize];
        if self.next.p_boundary {
            loop {
                match self.source.read(&mut input[..1]) {
                    Ok(0) => return Ok(false),
                    Ok(_) => break,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e),
                }
            }
            self.source.read_exact(&mut input[1..])?;
        } else {
            self.source.read_exact(input)?;
        }
        let need = self.next.p_history as usize;
        if need > self.history.len() {
            self.history
                .try_reserve_exact(need.next_power_of_two() - self.history.len())
                .map_err(io::Error::other)?;
            self.history.resize(need, 0);
        }
        self.next = rustv::rv_zstd_next(
            input,
            &mut self.work,
            &mut self.history,
            &mut self.output,
            self.max_log,
        );
        if self.next.p_error != 0 {
            return Err(invalid(self.next.p_error));
        }
        self.cursor = 0;
        Ok(true)
    }
}

impl<R: Read> Read for Decoder<R> {
    fn read(&mut self, dest: &mut [u8]) -> io::Result<usize> {
        if dest.is_empty() {
            return Ok(0);
        }
        while self.cursor == self.next.p_written as usize {
            if !self.advance()? {
                return Ok(0);
            }
        }
        let n = dest.len().min(self.next.p_written as usize - self.cursor);
        dest[..n].copy_from_slice(&self.output[self.cursor..self.cursor + n]);
        self.cursor += n;
        Ok(n)
    }
}
