// SPDX-License-Identifier: GPL-3.0-only
//! Seek on one open handle. Never reopen the path to fetch a page.
use super::{rv__Catalog as Catalog, rv__Window, Column, Failure, RvList};
use rustv_std::block_on;
use std::{
    fs::File,
    io::{Seek, SeekFrom},
    path::Path,
    sync::Arc,
};

pub(super) type Metadata = (u64, RvList<Column>, RvList<(u64, u64, u64)>);
pub(super) type Rows = (rv__Window, u64, RvList<String>);

pub(super) fn open(path: &Path) -> Result<File, Failure> {
    if !std::fs::symlink_metadata(path)?.file_type().is_file() {
        return Err("expected a regular Parquet file".into());
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err("expected a regular Parquet file".into());
    }
    Ok(file)
}

fn segment(file: &mut File, at: u64, size: u64) -> Result<Vec<u8>, Failure> {
    file.seek(SeekFrom::Start(at))?;
    let mut data = Vec::new();
    data.try_reserve_exact(size.try_into()?)?;
    rustv_modules::io::read_prefix(file, size, &mut data)?;
    Ok(data)
}

pub(super) fn catalog(file: &mut File) -> Result<Catalog, Failure> {
    let size = file.metadata()?.len();
    let read = rustv_std::RvDirect(async |(at, len)| {
        segment(file, at, len).map(Arc::from).map_err(|e| e.to_string())
    });
    let (raw, offset) = block_on(super::rv__read_footer(size, read))?;
    Ok(block_on(super::rv__catalog(raw, offset))?)
}

pub(super) fn inspect(path: &Path) -> Result<Metadata, Failure> {
    let mut file = open(path)?;
    Ok(block_on(super::rv__summary(catalog(&mut file)?)))
}

use super::{
    rv__Band as Band, rv__Branch as Branch, rv__Datum as Datum,
    rv__PageCodec as Codec, rv__Payload as Payload,
};
use std::io::Cursor;

#[derive(Default)]
pub(super) struct Decoder {
    zstd: Option<zstd::bulk::Decompressor<'static>>,
}

struct Pages<'a> {
    file: &'a mut File,
    decoder: &'a mut Decoder,
}

impl Pages<'_> {
    fn read(&mut self, part: Payload) -> Result<Arc<[u8]>, Failure> {
        let data = segment(self.file, part.p_at, part.p_stored)?;
        if data.len() as u64 != part.p_stored {
            return Err("failed to fill whole buffer".into());
        }
        let prefix = usize::try_from(part.p_prefix)?;
        let expected = usize::try_from(part.p_plain)?;
        let (levels, packed) = data.split_at(prefix);
        let mut raw = Vec::new();
        match part.p_codec {
            Codec::v_Plain => return Ok(data.into()),
            Codec::v_Snappy => {
                if snap::raw::decompress_len(packed)? != expected - prefix {
                    return Err("wrong Snappy page length".into());
                }
                raw.try_reserve_exact(expected)?;
                raw.extend_from_slice(levels);
                raw.resize(expected, 0);
                let n = snap::raw::Decoder::new().decompress(packed, &mut raw[prefix..])?;
                raw.truncate(prefix + n);
            }
            Codec::v_Zstd => {
                if self.decoder.zstd.is_none() {
                    self.decoder.zstd = Some(zstd::bulk::Decompressor::new()?);
                }
                let decoder = self.decoder.zstd.as_mut().ok_or("missing Parquet decompressor")?;
                raw.try_reserve_exact(expected)?;
                raw.extend_from_slice(levels);
                let mut cursor = Cursor::new(&mut raw);
                cursor.set_position(part.p_prefix);
                decoder.decompress_to_buffer(packed, &mut cursor)?;
            }
        }
        Ok(raw.into())
    }
}

impl rustv_std::RvAction<(Payload,), Result<Arc<[u8]>, String>> for Pages<'_> {
    async fn rv_invoke(&mut self, (part,): (Payload,)) -> Result<Arc<[u8]>, String> {
        self.read(part).map_err(|e| e.to_string())
    }
}

impl Decoder {
    pub(super) fn read_column(
        &mut self,
        file: &mut File,
        node: &Branch,
        group: &Band,
        low: u64,
        high: u64,
    ) -> Result<RvList<Datum>, Failure> {
        Ok(block_on(super::rv__read_column(
            node.clone(),
            group.clone(),
            low,
            high,
            Pages { file, decoder: self },
        ))?)
    }
}

pub(super) fn read_page(
    path: &Path,
    offset: u64,
    limit: u64,
    names: RvList<String>,
) -> Result<Rows, Failure> {
    let mut file = open(path)?;
    let meta = catalog(&mut file)?;
    let mut decoder = Decoder::default();
    let pages = Pages { file: &mut file, decoder: &mut decoder };
    Ok(block_on(super::rv__read_rows(meta, offset, limit, names, pages))?)
}

pub(super) fn project(path: &Path, names: RvList<String>) -> Result<RvList<String>, Failure> {
    let mut file = open(path)?;
    let meta = catalog(&mut file)?;
    let mut decoder = Decoder::default();
    let pages = Pages { file: &mut file, decoder: &mut decoder };
    Ok(block_on(super::rv__project_strings(meta, names, pages))?)
}
