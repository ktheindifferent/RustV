// SPDX-License-Identifier: GPL-3.0-only
// Shared by native programs, the playground and compiled web applications.
// Use the same rounded integer operations on every target.

#[allow(unused, nonstandard_style)]
#[forbid(unsafe_code)]
mod transforms {
    use super::Image;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/raster.rs"));
}

mod host {
    use super::transforms::native::{Buffer, View};
    use super::{size, Image};
    use std::sync::Arc;

    fn input(data: View<'_>) -> Result<&[u8], String> {
        match data {
            View::Read(bytes) => Ok(bytes),
            View::Cells(_) => Err("expected an immutable image payload".into()),
        }
    }

    pub(super) fn rv_payload(
        data: Arc<[u8]>,
        read: impl Fn(View) -> Result<Image, String>,
    ) -> Result<Image, String> {
        read(View::Read(&data))
    }

    pub(super) fn rv_unpack(data: View, name: String) -> Result<Image, String> {
        super::decode(input(data)?, &name)
    }

    pub(super) fn rv_compress(source: Image, name: String, rgb: bool) -> Result<Arc<[u8]>, String> {
        super::encode(source, &name, rgb)
    }

    pub(super) fn rv_vectors() -> bool {
        cfg!(not(target_family = "wasm"))
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn rv_render_svg(data: View, compressed: bool, limit: u64) -> Result<Image, String> {
        super::svg(input(data)?, compressed, limit)
    }

    #[cfg(target_family = "wasm")]
    pub(super) fn rv_render_svg(_: View, _: bool, _: u64) -> Result<Image, String> {
        Err("unknown image format 'svg'".into())
    }

    pub(super) fn rv_canvas(
        width: u64,
        height: u64,
        draw: impl Fn(Buffer) -> Result<(), String>,
    ) -> Result<Image, String> {
        rv_dimensions(width, height)?;
        let mut data = vec![0; (width * height * 4) as usize];
        draw(Buffer::new(&mut data))?;
        Image::from_rgba(width, height, &data)
    }

    pub(super) fn rv_encode_pixels(
        source: Image,
        capacity: u64,
        write: impl Fn(View, Buffer) -> Result<u64, String>,
    ) -> Result<Arc<[u8]>, String> {
        rv_shape(source.clone())?;
        let (_, _, data) = source.rgba_pixels();
        rv_encoded(capacity, |out| write(View::Read(&data), out))
    }

    pub(super) fn rv_encoded(
        capacity: u64,
        write: impl Fn(Buffer) -> Result<u64, String>,
    ) -> Result<Arc<[u8]>, String> {
        let size = usize::try_from(capacity).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(size).map_err(|e| e.to_string())?;
        bytes.resize(size, 0);
        let len = write(Buffer::new(&mut bytes))?;
        if len > capacity {
            return Err("image encoder exceeded the output buffer".into());
        }
        Ok(Arc::from(&bytes[..len as usize]))
    }

    pub(super) fn rv_pixel_limit() -> u64 {
        super::PIXELS
    }

    pub(super) fn rv_storage(
        count: u64,
        action: impl Fn(Buffer) -> Result<u64, String>,
    ) -> Result<u64, String> {
        let mut scratch = Vec::new();
        let count = usize::try_from(count).map_err(|e| e.to_string())?;
        scratch.try_reserve_exact(count).map_err(|e| e.to_string())?;
        scratch.resize(count, 0);
        action(Buffer::new(&mut scratch))
    }

    pub(super) fn rv_scratch(count: u64, apply: impl Fn(super::transforms::native::F32Buffer)) {
        let mut temp = vec![0.0; count as usize];
        apply(super::transforms::native::F32Buffer::new(&mut temp));
    }

    pub(super) fn rv_dimensions(width: u64, height: u64) -> Result<(), String> {
        size(width, height).map(|_| ())
    }

    pub(super) fn rv_shape(source: Image) -> Result<(u64, u64), String> {
        let (w, h) = source.dimensions();
        rv_dimensions(w as u64, h as u64)?;
        Ok((w as u64, h as u64))
    }

    pub(super) fn rv_rebuild(
        source: Image,
        width: u64,
        height: u64,
        draw: impl Fn(View, Buffer, u64, u64),
    ) -> Result<Image, String> {
        rv_dimensions(width, height)?;
        let (w, h) = rv_shape(source.clone())?;
        let (_, _, data) = source.rgba_pixels();
        let mut out = vec![0; (4 * width * height) as usize];
        draw(View::Read(&data), Buffer::new(&mut out), w, h);
        Image::from_rgba(width, height, &out)
    }

    pub(super) fn rv_edit(
        source: Image,
        apply: impl Fn(Buffer, u64, u64) -> Result<(), String>,
    ) -> Result<Image, String> {
        let (w, h) = rv_shape(source.clone())?;
        let (_, _, mut data) = source.rgba_pixels();
        apply(Buffer::new(&mut data), w, h)?;
        Image::from_rgba(w, h, &data)
    }

    pub(super) fn rv_inspect(
        source: Image,
        apply: impl Fn(View, u64, u64) -> Result<(), String>,
    ) -> Result<(), String> {
        let (w, h) = rv_shape(source.clone())?;
        let (_, _, data) = source.rgba_pixels();
        apply(View::Read(&data), w, h)
    }
}

pub fn rv_grayscale(source: Image) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_grayscale(source)))
}

pub fn rv_threshold(source: Image, cutoff: u64) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_threshold(source, cutoff)))
}

pub fn rv_tint(source: Image, color: u64) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_tint(source, color)))
}

pub fn rv_invert(source: Image) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_invert(source)))
}

pub fn rv_overlay(base: Image, layer: Image, x: i64, y: i64) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_overlay(base, layer, x, y)))
}

pub fn rv_pixelate(source: Image, block: u64) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_pixelate(source, block)))
}

pub fn rv_blur(source: Image, radius: u64) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_blur(source, radius)))
}

pub fn rv_crop(
    source: Image,
    x: u64,
    y: u64,
    width: u64,
    height: u64,
) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_crop(source, x, y, width, height)))
}

pub fn rv_rotate(source: Image, degrees: u64) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_rotate(source, degrees)))
}

pub fn rv_flip(source: Image, horizontal: bool) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_flip(source, horizontal)))
}

pub fn rv_resize(
    source: Image,
    width: u64,
    height: u64,
    filter: String,
) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_resize(source, width, height, filter)))
}

pub fn rv_thumbnail(source: Image, width: u64, height: u64) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || transforms::rv_thumbnail(source, width, height)))
}
