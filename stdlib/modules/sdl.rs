// SPDX-License-Identifier: GPL-3.0-only
//! Portable RustV-SDL operations shared by the SDK and the playground.
//! The included functions come from the same pinned RustV sources that
//! implement the native SDL entry points in the Linux Lantern SDK.
#![forbid(unsafe_code)]
use rustv_std::{worker, Image, RvList};
use std::sync::Arc;

mod generated {
    include!(env!("RUSTV_SDL_SLICES_RS"));
}
use generated::rustv as port;

// The same RustV sources implement the optional SDL C bindings. Borrow
// byte slices only for the duration of one synchronous call.
#[allow(non_snake_case)]
mod host {
    use super::policy::native::View;
    use std::sync::Arc;

    pub(super) fn rv__string_view<T>(text: String, read: impl Fn(View) -> T) -> T {
        read(View::Read(text.as_bytes()))
    }

    pub(super) fn rv__byte_view<T>(data: Arc<[u8]>, read: impl Fn(View) -> T) -> T {
        read(View::Read(&data))
    }

    pub(super) fn rv__copied(input: View<'_>) -> Arc<[u8]> {
        match input {
            View::Read(data) => data.into(),
            View::Cells(data) => data.iter().map(std::cell::Cell::get).collect(),
        }
    }
}
#[allow(unused, nonstandard_style)]
mod policy {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/sdl_api.rs"));
}
pub use policy::{rv_DateTime as DateTime, rv_DayInfo as DayInfo, rv_Roll as Roll};
impl Eq for DateTime {}
impl Eq for DayInfo {}

#[path = "sdl_audio_stream.rs"]
mod audio_stream;
pub use audio_stream::AudioStream;
#[path = "sdl_bitmap.rs"]
pub(super) mod bitmap;
#[path = "sdl_draw.rs"]
mod draw;
#[path = "sdl_index.rs"]
pub mod index;
#[path = "sdl_pixels.rs"]
mod pixels;
use pixels::packed_format as details;
#[path = "sdl_mesh.rs"]
pub mod mesh;
#[path = "sdl_stamp.rs"]
pub mod stamp;
#[path = "sdl_stream.rs"]
mod stream;
#[path = "sdl_wave.rs"]
#[doc(hidden)]
pub mod wave;
pub use stream::Stream;

/// Open an independent copy of the bytes at position zero.
pub async fn rv_memory(data: Arc<[u8]>, mode: String) -> Result<Stream, String> {
    Stream::open(&data, &mode, stream::LIMIT)
}

/// Start with an empty growable file.
pub async fn rv_writer() -> Stream {
    Stream::writer(stream::LIMIT)
}

pub async fn rv_tell(stream: Stream) -> u64 {
    stream.tell()
}

pub async fn rv_stream_size(stream: Stream) -> u64 {
    stream.size()
}

pub async fn rv_seek(stream: Stream, offset: i64, origin: String) -> Result<u64, String> {
    stream.seek(offset, origin)
}

/// Return a snapshot without changing the cursor.
pub async fn rv_contents(stream: Stream) -> Arc<[u8]> {
    stream.contents()
}

pub async fn rv_read_bytes(stream: Stream, count: u64) -> Arc<[u8]> {
    stream.read(count)
}

pub async fn rv_read_exact(stream: Stream, count: u64) -> Result<Arc<[u8]>, String> {
    stream.read_exact(count)
}

pub async fn rv_write_bytes(stream: Stream, data: Arc<[u8]>) -> Result<u64, String> {
    stream.write(&data)
}

pub async fn rv_read_uint(stream: Stream, format: String) -> Result<u64, String> {
    stream.read_uint(format)
}

pub async fn rv_read_int(stream: Stream, format: String) -> Result<i64, String> {
    stream.read_int(format)
}

pub async fn rv_write_uint(stream: Stream, format: String, value: u64) -> Result<(), String> {
    stream.write_uint(format, value)
}

pub async fn rv_write_int(stream: Stream, format: String, value: i64) -> Result<(), String> {
    stream.write_int(format, value)
}

const DRAW_LIMIT: u64 = if cfg!(target_family = "wasm") {
    2 * 1024 * 1024
} else {
    64 * 1024 * 1024
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub p_x: f32,
    pub p_y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub p_x: f32,
    pub p_y: f32,
    pub p_width: u64,
    pub p_height: u64,
}

pub async fn rv_point(x: f32, y: f32) -> Point {
    Point { p_x: x, p_y: y }
}

pub async fn rv_rect(x: f32, y: f32, width: u64, height: u64) -> Rect {
    Rect {
        p_x: x,
        p_y: y,
        p_width: width,
        p_height: height,
    }
}

pub async fn rv_surface(width: u64, height: u64, rgba: u64) -> Result<Image, String> {
    worker(move || draw::surface(width, height, rgba)).await
}

pub async fn rv_blit(
    canvas: Image,
    source: Image,
    target: Rect,
    tint: u64,
    mode: String,
) -> Result<Image, String> {
    worker(move || stamp::copy(canvas, source, None, target, tint, &mode)).await
}

pub async fn rv_blit_region(
    canvas: Image,
    source: Image,
    crop: Rect,
    target: Rect,
    tint: u64,
    mode: String,
) -> Result<Image, String> {
    worker(move || stamp::copy(canvas, source, Some(crop), target, tint, &mode)).await
}

pub async fn rv_draw_points(
    canvas: Image,
    points: RvList<Point>,
    rgba: u64,
    mode: String,
) -> Result<Image, String> {
    worker(move || draw::paint(canvas, draw::Batch::Points(points), rgba, &mode)).await
}

pub async fn rv_draw_lines(
    canvas: Image,
    points: RvList<Point>,
    rgba: u64,
    mode: String,
) -> Result<Image, String> {
    worker(move || draw::paint(canvas, draw::Batch::Lines(points), rgba, &mode)).await
}

pub async fn rv_fill_rects(
    canvas: Image,
    rects: RvList<Rect>,
    rgba: u64,
    mode: String,
) -> Result<Image, String> {
    worker(move || draw::paint(canvas, draw::Batch::Rects(rects), rgba, &mode)).await
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub p_x: f32,
    pub p_y: f32,
    pub p_u: f32,
    pub p_v: f32,
    pub p_rgba: u64,
}

pub async fn rv_vertex(x: f32, y: f32, u: f32, v: f32, rgba: u64) -> Vertex {
    Vertex {
        p_x: x,
        p_y: y,
        p_u: u,
        p_v: v,
        p_rgba: rgba,
    }
}

pub async fn rv_geometry(
    canvas: Image,
    source: Image,
    vertices: RvList<Vertex>,
    indices: RvList<u64>,
) -> Result<Image, String> {
    worker(move || {
        let (w, h, mut data) = canvas.rgba_pixels();
        let (sw, sh, texture) = source.rgba_pixels();
        super::raster::size(w as u64, h as u64)?;
        super::raster::size(sw as u64, sh as u64)?;
        let (v, i) = mesh::pack(vertices, indices)?;
        mesh::rgba(&v, &i, (&texture, sw, sh), (&mut data, w, h))?;
        Image::from_rgba(w as u64, h as u64, &data)
    })
    .await
}

pub async fn rv_gamepad_label(model: String, button: String) -> Result<String, String> {
    policy::rv_gamepad_label(model, button)
}

pub async fn rv_gamepad_value(control: String, element: String, raw: i64) -> Result<i64, String> {
    policy::rv_gamepad_value(control, element, raw)
}

pub async fn rv_roll(state: u64, limit: u64) -> Result<Roll, String> {
    policy::rv_roll(state, limit)
}

pub async fn rv_crc16(seed: u64, data: Arc<[u8]>) -> u64 {
    worker(move || policy::rv_crc16(seed, data)).await
}

pub async fn rv_crc32(seed: u64, data: Arc<[u8]>) -> u64 {
    worker(move || policy::rv_crc32(seed, data)).await
}

pub async fn rv_murmur3(data: Arc<[u8]>, seed: u64) -> u64 {
    worker(move || policy::rv_murmur3(data, seed)).await
}

fn plane(w: u64, h: u64) -> port::rv_SdlPlane {
    port::rv_SdlPlane(w, h, w * 4)
}

pub async fn rv_nine_slice(
    source: Image,
    width: u64,
    height: u64,
    left: u64,
    top: u64,
    right: u64,
    bottom: u64,
) -> Result<Image, String> {
    super::raster::size(width, height)?;
    worker(move || {
        let (w, h, bytes) = source.rgba_pixels();
        let mut out = vec![0; (width * height * 4) as usize];
        if !port::rv_stamp_panel(
            &bytes,
            plane(w as u64, h as u64),
            &mut out,
            plane(width, height),
            left,
            top,
            right,
            bottom,
        ) {
            return Err(
                "nine-slice borders must leave a source center and fit the destination".into(),
            );
        }
        Image::from_rgba(width, height, &out)
    })
    .await
}

pub async fn rv_resize(
    source: Image,
    width: u64,
    height: u64,
    filter: String,
) -> Result<Image, String> {
    super::raster::size(width, height)?;
    if !matches!(filter.as_str(), "nearest" | "linear") {
        return Err("sdl.resize expects nearest or linear".into());
    }
    worker(move || {
        let (w, h, bytes) = source.rgba_pixels();
        let from = plane(w as u64, h as u64);
        let to = plane(width, height);
        let mut out = vec![0; (width * height * 4) as usize];
        // Choose full intermediate precision on every platform.
        let ok = if filter == "nearest" {
            port::rv_sdl_nearest(&bytes, from, &mut out, to, 4, true)
        } else {
            port::rv_sdl_bilinear(&bytes, from, &mut out, to, true, true)
        };
        if !ok {
            return Err("unsupported SDL image layout".into());
        }
        Image::from_rgba(width, height, &out)
    })
    .await
}

// Rotation samples all four channels independently. Lantern can pass its
// packed ARGB pixels directly in native byte order. The playground uses RGBA.
pub fn rotate_pixels(
    bytes: &[u8],
    w: usize,
    h: usize,
    degrees: f32,
    filter: &str,
) -> Result<(usize, usize, Vec<u8>), String> {
    rotate_checked(bytes, w, h, degrees, filter, |w, h| {
        super::raster::size(w, h).is_ok()
    })
}

// A frozen playground frame can be wider than a standard image. Check
// both the original and the rotated bounding box against the caller's cap.
pub(crate) fn rotate_checked(
    bytes: &[u8],
    w: usize,
    h: usize,
    degrees: f32,
    filter: &str,
    fits: impl Fn(u64, u64) -> bool,
) -> Result<(usize, usize, Vec<u8>), String> {
    let (w, h) = (w as u64, h as u64);
    if !fits(w, h) {
        return Err("invalid image dimensions".into());
    }
    if bytes.len() != (w * h * 4) as usize {
        return Err("invalid rotation source".into());
    }
    if !degrees.is_finite() {
        return Err("rotation expects a finite angle in degrees".into());
    }
    let smooth = match filter {
        "nearest" => false,
        "linear" => true,
        _ => return Err("rotation expects nearest or linear".into()),
    };
    let center = port::rv_SdlPoint2(w as f32 * 0.5, h as f32 * 0.5);
    let turn = port::rv_sdl_rotation(w, h, degrees.into(), center);
    let (width, height) = (turn.p_bounds.p_w as u64, turn.p_bounds.p_h as u64);
    if !fits(width, height) {
        return Err("invalid image dimensions".into());
    }
    let mut out = vec![0; (width * height * 4) as usize];
    if !port::rv_sdl_rotate(
        bytes,
        plane(w, h),
        &mut out,
        plane(width, height),
        4,
        turn,
        center,
        false,
        false,
        smooth,
    ) {
        return Err("unsupported SDL rotation layout".into());
    }
    Ok((width as usize, height as usize, out))
}

pub async fn rv_rotate(source: Image, degrees: f32, filter: String) -> Result<Image, String> {
    worker(move || {
        let (w, h, bytes) = source.rgba_pixels();
        let (width, height, out) = rotate_pixels(&bytes, w, h, degrees, &filter)?;
        Image::from_rgba(width as u64, height as u64, &out)
    })
    .await
}

pub async fn rv_flip(source: Image, horizontal: bool, vertical: bool) -> Result<Image, String> {
    if !horizontal && !vertical {
        return Ok(source);
    }
    worker(move || {
        let (w, h, mut pixels) = source.rgba_pixels();
        let pitch = (w * 4) as u64;
        if horizontal && !port::rv_sdl_flip_horizontal(&mut pixels, pitch, w as u64, 4)
            || vertical && !port::rv_sdl_flip_vertical(&mut pixels, pitch)
        {
            return Err("unsupported SDL image layout".into());
        }
        Image::from_rgba(w as u64, h as u64, &pixels)
    })
    .await
}

// Palette entries include alpha, so quantization can change transparency.
fn palette_bytes(palette: RvList<u64>) -> Result<Vec<u8>, String> {
    if !(1..=256).contains(&palette.len()) {
        return Err("an SDL palette needs 1 to 256 RGBA colors".into());
    }
    let mut values = Vec::with_capacity(palette.len() * 4);
    for pixel in palette.elements() {
        let packed = u32::try_from(pixel).map_err(|_| "expected RGBA colors in 0xRRGGBBAA form")?;
        values.extend_from_slice(&packed.to_be_bytes());
    }
    Ok(values)
}

pub async fn rv_closest(palette: RvList<u64>, rgba: u64) -> Result<u64, String> {
    if rgba > u32::MAX as u64 {
        return Err("expected an RGBA color in 0xRRGGBBAA form".into());
    }
    Ok(port::rv_sdl_find_color(&palette_bytes(palette)?, rgba))
}

pub async fn rv_quantize(source: Image, palette: RvList<u64>) -> Result<Image, String> {
    let colors = palette_bytes(palette)?;
    worker(move || index::quantize(source, &colors)).await
}

#[derive(Clone, Debug, PartialEq)]
pub struct IndexSpec {
    pub p_bits: u64,
    pub p_order: String,
}

pub async fn rv_index_spec(bits: u64, order: String) -> Result<IndexSpec, String> {
    let spec = IndexSpec {
        p_bits: bits,
        p_order: order,
    };
    spec.bitmap()?;
    Ok(spec)
}

pub async fn rv_index_bytes(width: u64, height: u64, spec: IndexSpec) -> Result<u64, String> {
    spec.bytes(width, height)
}

pub async fn rv_pack_indices(
    indices: Arc<[u8]>,
    width: u64,
    height: u64,
    spec: IndexSpec,
) -> Result<Arc<[u8]>, String> {
    worker(move || index::pack(&indices, width, height, &spec).map(Into::into)).await
}

pub async fn rv_unpack_indices(
    data: Arc<[u8]>,
    width: u64,
    height: u64,
    spec: IndexSpec,
) -> Result<Arc<[u8]>, String> {
    worker(move || index::unpack(&data, width, height, &spec).map(Into::into)).await
}

pub async fn rv_encode_indexed(
    source: Image,
    spec: IndexSpec,
    palette: RvList<u64>,
) -> Result<Arc<[u8]>, String> {
    let colors = palette_bytes(palette)?;
    worker(move || index::encode(source, &spec, &colors).map(Into::into)).await
}

pub async fn rv_indexed_image(
    data: Arc<[u8]>,
    width: u64,
    height: u64,
    spec: IndexSpec,
    palette: RvList<u64>,
) -> Result<Image, String> {
    let colors = palette_bytes(palette)?;
    worker(move || index::expand(&data, width, height, &spec, &colors)).await
}

#[derive(Clone, Debug, PartialEq)]
pub struct PixelSpec {
    pub p_format: String,
    pub p_space: String,
}

pub async fn rv_pixel_spec(format: String, space: String) -> Result<PixelSpec, String> {
    let spec = PixelSpec {
        p_format: format,
        p_space: space,
    };
    spec.layout()?;
    Ok(spec)
}

pub async fn rv_pixel_bytes(width: u64, height: u64, spec: PixelSpec) -> Result<u64, String> {
    spec.bytes(width, height)
}

pub async fn rv_pixel_pitch(width: u64, spec: PixelSpec) -> Result<u64, String> {
    spec.bytes(width, 1)?;
    Ok(port::rv_sdl_row_bytes(spec.p_format.as_bytes(), width))
}

pub async fn rv_pack_rows(
    data: Arc<[u8]>,
    width: u64,
    height: u64,
    pitch: u64,
    spec: PixelSpec,
) -> Result<Arc<[u8]>, String> {
    let area = Rect {
        p_x: 0.0,
        p_y: 0.0,
        p_width: width,
        p_height: height,
    };
    worker(move || pixels::update(None, width, height, spec, area, data, pitch)).await
}

pub async fn rv_update_pixels(
    data: Arc<[u8]>,
    width: u64,
    height: u64,
    spec: PixelSpec,
    area: Rect,
    patch: Arc<[u8]>,
    pitch: u64,
) -> Result<Arc<[u8]>, String> {
    worker(move || pixels::update(Some(data), width, height, spec, area, patch, pitch)).await
}

pub async fn rv_encode_pixels(source: Image, to: PixelSpec) -> Result<Arc<[u8]>, String> {
    worker(move || pixels::encode(source, to)).await
}

pub async fn rv_decode_pixels(
    data: Arc<[u8]>,
    width: u64,
    height: u64,
    from: PixelSpec,
) -> Result<Image, String> {
    worker(move || pixels::decode(data, width, height, from)).await
}

pub async fn rv_convert_pixels(
    data: Arc<[u8]>,
    width: u64,
    height: u64,
    from: PixelSpec,
    to: PixelSpec,
) -> Result<Arc<[u8]>, String> {
    worker(move || pixels::transcode(data, width, height, from, to)).await
}

pub async fn rv_pack(format: String, rgba: u64) -> Result<u64, String> {
    if rgba > u32::MAX as u64 {
        return Err("expected an RGBA color in 0xRRGGBBAA form".into());
    }
    Ok(port::rv_sdl_pack(&details(&format)?, rgba, true))
}

pub async fn rv_unpack(format: String, pixel: u64) -> Result<u64, String> {
    let layout = details(&format)?;
    if pixel >= 1u64 << layout[4] {
        return Err("pixel exceeds the selected SDL format".into());
    }
    Ok(port::rv_sdl_unpack(&layout, pixel))
}

const AUDIO_MIB: u64 = if cfg!(target_arch = "wasm32") { 8 } else { 32 };

/// Original WAVE encoding and the decoded, interleaved sample buffer.
#[derive(Clone, Debug, PartialEq)]
pub struct Wave {
    pub p_spec: AudioSpec,
    pub p_frames: u64,
    pub p_encoding: String,
    pub p_bits: u64,
    pub p_samples: Arc<[u8]>,
}

pub async fn rv_load_wav(data: Arc<[u8]>) -> Result<Wave, String> {
    wave::check_size(data.len() as u64)?;
    worker(move || wave::load(&data)).await
}

pub async fn rv_save_wav(samples: Arc<[u8]>, spec: AudioSpec) -> Result<Arc<[u8]>, String> {
    wave::check_size(samples.len() as u64)?;
    worker(move || wave::save(&samples, spec)).await
}

fn sample_format(format: &str) -> Result<u64, String> {
    Ok(match format {
        "u8" => 0x0008,
        "s8" => 0x8008,
        "s16le" => 0x8010,
        "s16be" => 0x9010,
        "s32le" => 0x8020,
        "s32be" => 0x9020,
        "f32le" => 0x8120,
        "f32be" => 0x9120,
        _ => return Err(format!("unknown SDL sample format '{format}'")),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct AudioSpec {
    pub p_format: String,
    pub p_channels: u64,
    pub p_rate: u64,
}

impl AudioSpec {
    fn native(&self) -> Result<port::rv_SdlAudioSpec, String> {
        let id = sample_format(&self.p_format)?;
        if !(1..=8).contains(&self.p_channels) {
            return Err("SDL audio expects 1 to 8 channels".into());
        }
        if !(8000..=192000).contains(&self.p_rate) {
            return Err("SDL audio expects a sample rate from 8000 to 192000 Hz".into());
        }
        Ok(port::rv_SdlAudioSpec(id, self.p_channels, self.p_rate))
    }
}

pub async fn rv_audio_spec(format: String, channels: u64, rate: u64) -> Result<AudioSpec, String> {
    let spec = AudioSpec {
        p_format: format,
        p_channels: channels,
        p_rate: rate,
    };
    spec.native()?;
    Ok(spec)
}

pub async fn rv_audio_frames(data: Arc<[u8]>, spec: AudioSpec) -> Result<u64, String> {
    let layout = spec.native()?;
    let plan = port::rv_sdl_audio_plan(data.len() as u64, layout, layout);
    plan.p_valid
        .then_some(plan.p_frames)
        .ok_or_else(|| "SDL audio requires complete interleaved sample frames".into())
}

/// Start a reusable converter for interleaved PCM sample frames.
pub async fn rv_audio_stream(from: AudioSpec, to: AudioSpec) -> Result<AudioStream, String> {
    AudioStream::open(from, to, AUDIO_MIB * 1024 * 1024)
}

/// Return all complete output available without padding the recording.
pub async fn rv_push_audio(stream: AudioStream, data: Arc<[u8]>) -> Result<Arc<[u8]>, String> {
    worker(move || stream.push(data, false)).await
}

/// Drain the filter and reset the stream for the next recording.
pub async fn rv_finish_audio(stream: AudioStream) -> Result<Arc<[u8]>, String> {
    worker(move || stream.push(Arc::from([]), true)).await
}

/// Each output lane selects a zero-based input channel or -1 for silence.
pub async fn rv_remap_audio(
    data: Arc<[u8]>,
    spec: AudioSpec,
    channels: RvList<i64>,
) -> Result<Arc<[u8]>, String> {
    worker(move || audio_stream::remap(data, spec, channels)).await
}

pub async fn rv_convert_audio(
    data: Arc<[u8]>,
    from: AudioSpec,
    to: AudioSpec,
) -> Result<Arc<[u8]>, String> {
    let from = from.native()?;
    let to = to.native()?;
    let plan = port::rv_sdl_audio_plan(data.len() as u64, from, to);
    if !plan.p_valid {
        return Err("SDL audio requires complete interleaved sample frames".into());
    }
    // Check the expanded size before allocating, including on wasm32.
    wave::check_size(data.len() as u64)?;
    wave::check_size(plan.p_size)?;
    if from.p_rate == to.p_rate && from.p_format == to.p_format && from.p_channels == to.p_channels
    {
        return Ok(data);
    }
    worker(move || {
        let mut result = vec![0; plan.p_size as usize];
        let mut scratch = vec![0; plan.p_work as usize];
        if !port::rv_sdl_convert_clip(&mut result, &data, &mut scratch, from, to) {
            return Err("SDL audio conversion failed".into());
        }
        Ok(Arc::from(result))
    })
    .await
}

pub async fn rv_mix(
    base: Arc<[u8]>,
    source: Arc<[u8]>,
    format: String,
    volume: f32,
) -> Result<Arc<[u8]>, String> {
    let id = sample_format(&format)?;
    if !(0.0..=1.0).contains(&volume) {
        return Err("sdl.mix volume must be between 0 and 1".into());
    }
    if base.len() != source.len() {
        return Err("sdl.mix expects equal-length sample buffers".into());
    }
    worker(move || {
        let mut output = base.to_vec();
        if !port::rv_sdl_mix_audio(&mut output, &source, id, volume) {
            return Err("invalid SDL audio buffers".into());
        }
        Ok(Arc::from(output))
    })
    .await
}

pub async fn rv_srgb_to_linear(value: f32) -> f32 {
    policy::rv_srgb_to_linear(value)
}

pub async fn rv_srgb_from_linear(value: f32) -> f32 {
    policy::rv_srgb_from_linear(value)
}

pub async fn rv_pq_to_nits(value: f32) -> f32 {
    policy::rv_pq_to_nits(value)
}

pub async fn rv_pq_from_nits(value: f32) -> f32 {
    policy::rv_pq_from_nits(value)
}

pub async fn rv_date(year: i64, month: u64, day: u64) -> Result<DateTime, String> {
    policy::rv_date(year, month, day)
}

pub async fn rv_day_info(date: DateTime) -> Result<DayInfo, String> {
    policy::rv_day_info(date)
}

pub async fn rv_utc(nanos: i64) -> DateTime {
    policy::rv_utc(nanos)
}

pub async fn rv_timestamp(date: DateTime) -> Result<i64, String> {
    policy::rv_timestamp(date)
}

pub async fn rv_to_filetime(nanos: i64) -> u64 {
    policy::rv_to_filetime(nanos)
}

pub async fn rv_from_filetime(ticks: u64) -> i64 {
    policy::rv_from_filetime(ticks)
}

pub async fn rv_ticks_ns(start: u64, now: u64, frequency: u64) -> Result<u64, String> {
    policy::rv_ticks_ns(start, now, frequency)
}

pub async fn rv_ticks_ms(start: u64, now: u64, frequency: u64) -> Result<u64, String> {
    policy::rv_ticks_ms(start, now, frequency)
}
