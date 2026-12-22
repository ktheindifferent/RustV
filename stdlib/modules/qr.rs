// SPDX-License-Identifier: GPL-3.0-only
//! Immutable QR symbols with independent text, vector and pixel renderers.
use super::raster;
use rustv_std::{prelude::TaskFuture, worker, Image, RvList};
use std::sync::Arc;

#[allow(unused, nonstandard_style)]
#[forbid(unsafe_code)]
mod rustv {
    use super::Image;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/qr.rs"));
}

mod host {
    use super::{raster, rustv, Arc, Image};
    use image::DynamicImage;
    use rqrr::BitGrid;

    pub(super) fn rv_dimensions(edge: u64) -> Result<(), String> {
        raster::size(edge, edge).map(|_| ())
    }

    pub(super) fn rv_picture(edge: u64, rgba: Arc<[u8]>) -> Result<Image, String> {
        Image::from_rgba(edge, edge, &rgba)
    }

    pub(super) fn rv_as_text(data: Arc<[u8]>) -> Result<String, String> {
        std::str::from_utf8(&data)
            .map(str::to_owned)
            .map_err(|e| e.to_string())
    }

    pub(super) fn rv_grids(source: Image) -> Result<rustv::RvList<(u64, Arc<[u8]>)>, String> {
        let gray = DynamicImage::ImageRgba8(raster::pixels(source)?).into_luma8();
        let mut grids = Vec::new();
        if gray.width() >= 21 && gray.height() >= 21 {
            let mut scanner = rqrr::PreparedImage::prepare(gray);
            for symbol in scanner.detect_grids() {
                let n = symbol.grid.size();
                let mut cells = Vec::with_capacity(n * n);
                for y in 0..n {
                    for x in 0..n {
                        cells.push(symbol.grid.bit(y, x) as u8);
                    }
                }
                grids.push((n as u64, Arc::from(cells)));
            }
        }
        Ok(rustv::RvList::from_vec(grids))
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

pub fn rv_read_bytes(source: Image) -> TaskFuture<Result<RvList<Arc<[u8]>>, String>> {
    Box::pin(worker(move || {
        Ok(RvList::from_vec(rustv::rv_read_bytes(source)?.into_vec()))
    }))
}

pub fn rv_read(source: Image) -> TaskFuture<Result<RvList<String>, String>> {
    Box::pin(worker(move || {
        Ok(RvList::from_vec(rustv::rv_read(source)?.into_vec()))
    }))
}
