// SPDX-License-Identifier: GPL-3.0-only
//! Immutable QR symbols with independent text, vector and pixel renderers.
use super::raster;
use image::DynamicImage;
use rustv_std::{prelude::TaskFuture, worker, Image, RvList};
use std::sync::Arc;

#[allow(unused, nonstandard_style)]
#[forbid(unsafe_code)]
mod rustv {
    use super::Image;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/qr.rs"));
}

mod host {
    use super::{raster, Arc, Image};

    pub(super) fn rv_dimensions(edge: u64) -> Result<(), String> {
        raster::size(edge, edge).map(|_| ())
    }

    pub(super) fn rv_picture(edge: u64, rgba: Arc<[u8]>) -> Result<Image, String> {
        Image::from_rgba(edge, edge, &rgba)
    }
}

pub type Code = rustv::rv_Code;

pub fn rv_encode(data: Arc<[u8]>, level: String) -> TaskFuture<Result<Code, String>> {
    Box::pin(worker(move || rustv::rv_encode(data, level)))
}

pub async fn rv_size(code: Code) -> u64 {
    rustv::rv_size(code)
}
pub async fn rv_version(code: Code) -> u64 {
    rustv::rv_version(code)
}
pub async fn rv_level(code: Code) -> String {
    rustv::rv_level(code)
}
pub async fn rv_dark(code: Code, x: u64, y: u64) -> Option<bool> {
    rustv::rv_dark(code, x, y)
}

pub fn rv_image(
    code: Code,
    margin: u64,
    scale: u64,
    invert: bool,
) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || rustv::rv_image(code, margin, scale, invert)))
}

pub fn rv_svg(code: Code, margin: u64, invert: bool) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || rustv::rv_svg(code, margin, invert)))
}

pub fn rv_unicode(code: Code, margin: u64, invert: bool) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || rustv::rv_unicode(code, margin, invert)))
}

fn scan(source: Image) -> Result<Vec<Vec<u8>>, String> {
    let gray = DynamicImage::ImageRgba8(raster::pixels(source)?).into_luma8();
    if gray.width() < 21 || gray.height() < 21 {
        return Ok(Vec::new());
    }
    let mut scanner = rqrr::PreparedImage::prepare(gray);
    scanner
        .detect_grids()
        .into_iter()
        .map(|grid| {
            let mut bytes = Vec::new();
            grid.decode_to(&mut bytes).map_err(|e| e.to_string())?;
            Ok(bytes)
        })
        .collect()
}

pub fn rv_read_bytes(source: Image) -> TaskFuture<Result<RvList<Arc<[u8]>>, String>> {
    Box::pin(worker(move || {
        Ok(RvList::from_vec(
            scan(source)?.into_iter().map(Arc::from).collect(),
        ))
    }))
}

pub fn rv_read(source: Image) -> TaskFuture<Result<RvList<String>, String>> {
    Box::pin(worker(move || {
        let text = scan(source)?
            .into_iter()
            .map(String::from_utf8)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        Ok(RvList::from_vec(text))
    }))
}
