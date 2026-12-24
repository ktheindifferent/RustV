// SPDX-License-Identifier: GPL-3.0-only
//! Still-image codecs and transforms shared by CLI tools and Lantern sprites.
#[cfg(not(target_family = "wasm"))]
use resvg::{tiny_skia, usvg};
use rustv_std::{prelude::TaskFuture, worker, Image};
use std::sync::Arc;

#[cfg(not(target_family = "wasm"))]
#[path = "../compression.rs"]
#[allow(dead_code)] // SVGZ uses only the single-member reader.
mod compression;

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

#[cfg(not(target_family = "wasm"))]
fn svg(bytes: &[u8], compressed: bool, limit: u64) -> Result<Image, String> {
    const TOO_LARGE: &str = "SVG source exceeds 8 MiB";
    let inflated;
    let raw = if compressed {
        inflated = compression::expand(bytes, limit, TOO_LARGE, |out, work| {
            compression::rustv::rv_gzip_member(bytes, 0, 0, limit, out, work)
        })?;
        inflated.as_slice()
    } else {
        bytes
    };
    let text = std::str::from_utf8(raw).map_err(|e| e.to_string())?;
    // A byte decoder must not read files referenced by the drawing. Also
    // disable embedded images to avoid recursive, unbounded SVG decodes.
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_str(text, &options).map_err(|e| e.to_string())?;
    let dimensions = tree.size().to_int_size();
    let (w, h) = size(dimensions.width().into(), dimensions.height().into())?;
    let mut buffer = tiny_skia::Pixmap::new(w, h).ok_or("invalid SVG dimensions")?;
    resvg::render(&tree, tiny_skia::Transform::default(), &mut buffer.as_mut());
    // tiny-skia stores premultiplied alpha, RustV textures store straight RGBA.
    let mut rgba = Vec::with_capacity(buffer.data().len());
    for pixel in buffer.pixels() {
        let color = pixel.demultiply();
        rgba.extend_from_slice(&[color.red(), color.green(), color.blue(), color.alpha()]);
    }
    Image::from_rgba(w.into(), h.into(), &rgba)
}

#[cfg(not(target_family = "wasm"))]
pub fn rv_decode_svg(data: Arc<[u8]>) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_decode_svg(data)))
}

pub fn rv_encode(source: Image, format: String) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || transforms::rv_encode(source, format)))
}

include!("raster_filters.rs");
