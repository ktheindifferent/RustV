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

    pub(super) fn rv_edit(
        source: Image,
        apply: impl Fn(Buffer, u64, u64) -> Result<(), String>,
    ) -> Result<Image, String> {
        let (w, h) = source.dimensions();
        size(w as u64, h as u64)?;
        let (_, _, mut data) = source.rgba_pixels();
        apply(Buffer::new(&mut data), w as u64, h as u64)?;
        Image::from_rgba(w as u64, h as u64, &data)
    }

    pub(super) fn rv_inspect(
        source: Image,
        apply: impl Fn(View, u64, u64) -> Result<(), String>,
    ) -> Result<(), String> {
        let (w, h) = source.dimensions();
        size(w as u64, h as u64)?;
        let (_, _, data) = source.rgba_pixels();
        apply(View::Read(&data), w as u64, h as u64)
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

// Sum the premultiplied channels, keeping full precision until the final
// division. With the image size limit each sum fits within 42 bits.
#[derive(Clone, Copy, Default)]
struct ColorSum([u64; 4]);

impl ColorSum {
    fn sample(pixel: image::Rgba<u8>) -> Self {
        let [r, g, b, a] = pixel.0.map(u64::from);
        Self([r * a, g * a, b * a, a])
    }

    fn add(&mut self, other: Self) {
        for (a, b) in self.0.iter_mut().zip(other.0) {
            *a += b;
        }
    }

    fn remove(&mut self, other: Self) {
        for (a, b) in self.0.iter_mut().zip(other.0) {
            *a -= b;
        }
    }

    fn average(self, count: u32) -> image::Rgba<u8> {
        let count = u64::from(count);
        let sum = self.0[3];
        let alpha = ((sum + count / 2) / count) as u8;
        if alpha == 0 {
            return image::Rgba([0; 4]);
        }
        let [r, g, b, _] = self.0.map(|x| ((x + sum / 2) / sum) as u8);
        image::Rgba([r, g, b, alpha])
    }
}

pub fn rv_pixelate(source: Image, block: u64) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || {
        if block == 0 {
            return Err("expected a positive pixel block size".into());
        }
        let mut out = pixels(source)?;
        if block == 1 {
            return texture(out);
        }
        let (width, height) = out.dimensions();
        let block = block.min(EDGE) as u32;
        for top in (0..height).step_by(block as usize) {
            let bottom = height.min(top + block);
            for left in (0..width).step_by(block as usize) {
                let right = width.min(left + block);
                let mut sum = ColorSum::default();
                for y in top..bottom {
                    for x in left..right {
                        sum.add(ColorSum::sample(*out.get_pixel(x, y)));
                    }
                }
                let average = sum.average((right - left) * (bottom - top));
                for y in top..bottom {
                    for x in left..right {
                        out.put_pixel(x, y, average);
                    }
                }
            }
        }
        texture(out)
    }))
}

// Slide a row of column sums across the image. Even a full-image
// radius takes linear work and one accumulator per input column.
fn box_blur(input: &RgbaImage, radius: u32) -> RgbaImage {
    let (width, height) = input.dimensions();
    let mut out = RgbaImage::new(width, height);
    let mut columns = vec![ColorSum::default(); width as usize];
    for row in input.rows().take(radius as usize) {
        for (x, pixel) in row.enumerate() {
            columns[x].add(ColorSum::sample(*pixel));
        }
    }
    for y in 0..height {
        for (x, column) in columns.iter_mut().enumerate() {
            if y > radius {
                column.remove(ColorSum::sample(*input.get_pixel(x as u32, y - radius - 1)));
            }
            if y + radius < height {
                column.add(ColorSum::sample(*input.get_pixel(x as u32, y + radius)));
            }
        }
        let rows = height.min(y + radius + 1) - y.saturating_sub(radius);
        let mut sum = ColorSum::default();
        for column in columns.iter().take(radius as usize) {
            sum.add(*column);
        }
        for x in 0..width {
            if x > radius {
                sum.remove(columns[(x - radius - 1) as usize]);
            }
            if x + radius < width {
                sum.add(columns[(x + radius) as usize]);
            }
            let cols = width.min(x + radius + 1) - x.saturating_sub(radius);
            out.put_pixel(x, y, sum.average(rows * cols));
        }
    }
    out
}

pub fn rv_blur(source: Image, radius: u64) -> TaskFuture<Result<Image, String>> {
    Box::pin(worker(move || {
        let input = pixels(source)?;
        if radius == 0 {
            return texture(input);
        }
        texture(box_blur(&input, radius.min(EDGE) as u32))
    }))
}
