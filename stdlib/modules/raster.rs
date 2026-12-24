// SPDX-License-Identifier: GPL-3.0-only
//! Still-image codecs and transforms shared by CLI tools and Lantern sprites.
use rustv_std::{prelude::TaskFuture, worker, Image};
use std::sync::Arc;

const EDGE: u64 = if cfg!(target_family = "wasm") {
    512
} else {
    16_384
};
const PIXELS: u64 = if cfg!(target_family = "wasm") {
    512 * 512
} else {
    64 * 1024 * 1024
};

pub(super) fn size(width: u64, height: u64) -> Result<(u32, u32), String> {
    if !(1..=EDGE).contains(&width) || !(1..=EDGE).contains(&height) || width * height > PIXELS {
        return Err("invalid image dimensions".into());
    }
    Ok((width as u32, height as u32))
}

fn decode(bytes: &[u8], name: &str) -> Result<Image, String> {
    if name == "bmp" {
        return super::sdl::bitmap::decode(bytes);
    }
    Err(format!("unknown image format '{name}'"))
}

fn encode(source: Image, name: &str) -> Result<Arc<[u8]>, String> {
    if name == "bmp" {
        return super::sdl::bitmap::encode(source);
    }
    Err(format!("unknown image format '{name}'"))
}

#[cfg(target_family = "wasm")]
pub(crate) fn decode_bytes(data: &[u8]) -> Result<Image, String> {
    transforms::rv__decode(transforms::native::View::Read(data))
}

/// Detect the format by its magic bytes. Use decode_as for headerless formats.
pub fn rv_decode(data: Arc<[u8]>) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_decode(data)))
}

pub fn rv_decode_as(data: Arc<[u8]>, format: String) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_decode_as(data, format)))
}

pub fn rv_decode_svg(data: Arc<[u8]>) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_decode_svg(data)))
}

pub fn rv_encode(source: Image, format: String) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || transforms::rv_encode(source, format)))
}

include!("raster_filters.rs");
