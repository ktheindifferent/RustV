// SPDX-License-Identifier: GPL-3.0-only
//! Seek on one open handle. Never reopen the path to fetch a page.
use super::{rv__Catalog as Catalog, rv__Window, Column, Failure, RvList};
use rustv_std::block_on;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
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

pub(super) fn catalog(file: &mut File) -> Result<Catalog, Failure> {
    let size = file.metadata()?.len();
    let mut header = [0; 4];
    file.rewind()?;
    file.read_exact(&mut header)?;
    let mut tail = [0; 8];
    file.seek(SeekFrom::End(-8))?;
    file.read_exact(&mut tail)?;
    if header != *b"PAR1" || tail[4..] != *b"PAR1" {
        return Err("invalid Parquet file signature".into());
    }
    let len = u32::from_le_bytes(tail[..4].try_into()?) as u64;
    block_on(super::rv__footer_size(len))?;
    if len + 12 > size {
        return Err("invalid Parquet footer length".into());
    }
    let offset = size - 8 - len;
    file.seek(SeekFrom::Start(offset))?;
    let mut raw = Vec::new();
    raw.try_reserve_exact(len.try_into()?)?;
    file.take(len).read_to_end(&mut raw)?;
    if raw.len() as u64 != len {
        return Err("truncated Parquet footer".into());
    }
    Ok(block_on(super::rv__catalog(Arc::from(raw), offset))?)
}

pub(super) fn inspect(path: &Path) -> Result<Metadata, Failure> {
    let mut file = open(path)?;
    Ok(block_on(super::rv__summary(catalog(&mut file)?)))
}

use super::{
    rv__Band as Band, rv__Branch as Branch, rv__Datum as Datum, rv__Head as Head,
    rv__Location as Location, rv__Mark as Mark, rv__Part as Part,
};
use std::io::Cursor;

// Start with a small header read. Rewind to the declared boundary before
// reading the body, including when the header contains large statistics.
fn header(file: &mut File, pos: u64, remaining: u64) -> Result<Head, Failure> {
    let max = remaining.min(16 * 1024 * 1024) as usize;
    let mut size = max.min(128);
    loop {
        file.seek(SeekFrom::Start(pos))?;
        let mut raw = vec![0; size];
        file.read_exact(&mut raw)?;
        match block_on(super::rv__page_header(Arc::from(raw))) {
            Ok(head) => {
                if head.p_header + head.p_stored > remaining {
                    return Err("page exceeds Parquet column".into());
                }
                return Ok(head);
            }
            Err(e)
                if size < max
                    && (e.starts_with("truncated") || e == "invalid Thrift collection size") =>
            {
                size = (size * 4).min(max);
            }
            Err(e) => return Err(e.into()),
        }
    }
}

#[derive(Default)]
pub(super) struct Decoder {
    zstd: Option<zstd::bulk::Decompressor<'static>>,
}

impl Decoder {
    fn body(
        &mut self,
        file: &mut File,
        at: u64,
        head: &Head,
        codec: u64,
    ) -> Result<Arc<[u8]>, Failure> {
        file.seek(SeekFrom::Start(at))?;
        let mut data = vec![0; head.p_stored.try_into()?];
        file.read_exact(&mut data)?;
        let expected = usize::try_from(head.p_plain)?;
        if codec == 0 || !head.p_compressed {
            if data.len() != expected {
                return Err("wrong Parquet page length".into());
            }
            return Ok(data.into());
        }
        let prefix = usize::try_from(head.p_rep_bytes + head.p_def_bytes)?;
        let (levels, packed) = data.split_at(prefix);
        let mut raw = Vec::new();
        raw.try_reserve_exact(expected)?;
        raw.extend_from_slice(levels);
        let written = match codec {
            1 => {
                if snap::raw::decompress_len(packed)? != expected - prefix {
                    return Err("wrong Snappy page length".into());
                }
                raw.resize(expected, 0);
                snap::raw::Decoder::new().decompress(packed, &mut raw[prefix..])?
            }
            6 => {
                if self.zstd.is_none() {
                    self.zstd = Some(zstd::bulk::Decompressor::new()?);
                }
                let decoder = self.zstd.as_mut().ok_or("missing Parquet decompressor")?;
                let mut cursor = Cursor::new(&mut raw);
                cursor.set_position(prefix as u64);
                decoder.decompress_to_buffer(packed, &mut cursor)?
            }
            _ => return Err(format!("unsupported Parquet compression {codec}").into()),
        };
        if written + prefix != expected {
            return Err("wrong decompressed Parquet length".into());
        }
        Ok(raw.into())
    }

    fn read_leaf(
        &mut self,
        file: &mut File,
        node: Branch,
        chunk: &Location,
        rows: u64,
        low: u64,
        high: u64,
    ) -> Result<RvList<Mark>, Failure> {
        let mut pos = chunk.p_start;
        let stop = pos + chunk.p_stored;
        let mut dictionary = None;
        let mut first_data = true;
        let mut seen = 0;
        let mut count = 0;
        let mut out = Vec::new();
        while pos < stop && count < chunk.p_values {
            let page = pos;
            let head = header(file, pos, stop - pos)?;
            let data = pos + head.p_header;
            pos = data + head.p_stored;
            if head.p_tag == 1 {
                continue;
            }
            if head.p_tag == 2 {
                if !first_data || dictionary.is_some() || page >= chunk.p_data {
                    return Err("unexpected Parquet dictionary".into());
                }
                let bytes = self.body(file, data, &head, chunk.p_codec)?;
                dictionary = Some(block_on(super::rv__dictionary(
                    node.clone(),
                    bytes,
                    head.p_count,
                ))?);
                continue;
            }
            if first_data {
                if page != chunk.p_data {
                    return Err("wrong Parquet data page offset".into());
                }
                first_data = false;
            }
            if head.p_count > chunk.p_values - count {
                return Err("too many Parquet page values".into());
            }
            count += head.p_count;
            if node.p_repetition == 0 && seen + head.p_count <= low {
                seen += head.p_count;
                continue;
            }
            let body = self.body(file, data, &head, chunk.p_codec)?;
            let dict = dictionary
                .clone()
                .unwrap_or_else(|| RvList::from_vec(Vec::new()));
            let (next, items) = block_on(super::rv__records(
                node.clone(),
                head,
                body,
                dict,
                seen,
                low,
                high,
            ))?;
            if next > rows {
                return Err("too many rows in Parquet column".into());
            }
            seen = next;
            if out.is_empty() {
                out = items.into_vec();
            } else {
                out.extend(items.into_vec());
            }
            if high < rows && (seen > high || (seen == high && node.p_repetition == 0)) {
                break;
            }
        }
        if seen < high || (high == rows && count != chunk.p_values) {
            return Err("truncated Parquet column".into());
        }
        Ok(RvList::from_vec(out))
    }

    pub(super) fn read_column(
        &mut self,
        file: &mut File,
        node: &Branch,
        group: &Band,
        low: u64,
        high: u64,
    ) -> Result<RvList<Datum>, Failure> {
        let mut streams = Vec::new();
        for leaf in block_on(super::rv__leaves(node.clone())).elements() {
            let chunk = group
                .p_chunks
                .as_slice()
                .get(usize::try_from(leaf.p_first)?)
                .ok_or("missing Parquet column")?;
            streams.push(self.read_leaf(file, leaf, chunk, group.p_rows, low, high)?);
        }
        Ok(block_on(super::rv__assemble(
            node.clone(),
            RvList::from_vec(streams),
            high - low,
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
    let columns = meta.p_fields.as_slice();
    let available = RvList::from_vec(columns.iter().map(|f| f.p_name.clone()).collect());
    let window = block_on(super::rv__window(
        offset,
        limit,
        meta.p_rows,
        names,
        available,
    ))?;
    let mut decoder = Decoder::default();
    let mut rows = Vec::new();
    let selected = window
        .p_indices
        .elements()
        .map(|i| &columns[i as usize])
        .collect::<Vec<_>>();
    let keys = RvList::from_vec(selected.iter().map(|f| f.p_name.clone()).collect());
    for (index, low, high) in block_on(super::rv__regions(
        meta.clone(),
        window.p_offset,
        window.p_count,
    ))
    .elements()
    {
        let group = &meta.p_groups.as_slice()[index as usize];
        let mut batch = Vec::new();
        for column in &selected {
            batch.push(decoder.read_column(&mut file, column, group, low, high)?);
        }
        let json = block_on(super::rv__objects(
            keys.clone(),
            RvList::from_vec(batch),
            high - low,
        ))?;
        if rows.is_empty() {
            rows = json.into_vec();
        } else {
            rows.extend(json.into_vec());
        }
    }
    Ok((window, meta.p_rows, RvList::from_vec(rows)))
}

pub(super) fn project(path: &Path, names: RvList<String>) -> Result<RvList<String>, Failure> {
    let mut file = open(path)?;
    let meta = catalog(&mut file)?;
    if meta.p_rows != 1 {
        return Err("expected one Parquet row".into());
    }
    let group = meta
        .p_groups
        .as_slice()
        .iter()
        .find(|g| g.p_rows == 1)
        .ok_or("expected one Parquet row group")?;
    let mut decoder = Decoder::default();
    let mut values = Vec::new();
    for index in block_on(super::rv__required(meta.p_fields.clone(), names))?.elements() {
        let column = &meta.p_fields.as_slice()[index as usize];
        let data = decoder.read_column(&mut file, column, group, 0, 1)?;
        let value = data.into_vec().pop().ok_or("missing projected string")?;
        values.push(block_on(super::rv__text_item(value))?);
    }
    Ok(RvList::from_vec(values))
}
