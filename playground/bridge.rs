// SPDX-License-Identifier: GPL-3.0-only
//! Typed in-memory calls from the playground worker. Object IDs are local to
//! one program. They never refer to paths, files, sockets or OS resources.
#[path = "json_input.rs"]
mod json_input;
#[path = "replay.rs"]
mod replay;
#[path = "math_calls.rs"]
mod math_calls;
use crate::identifiers as uuid;
use crate::regex_text::engine as regex;
use crate::{cli, color, hash, qr, raster, seeded, settings, Image, RvList};
#[path = "wire.rs"]
mod wire;
use wire::Value;
use std::{
    cell::RefCell,
    future::Future,
    path::PathBuf,
    sync::Arc,
    task::{Context, Poll, Waker},
};

// Only a completed top-level response can produce a frame length.
// Handles, offsets and audio sizes are still ordinary integers.
struct Frame(usize);
type Reply = Result<Frame, String>;

fn reply<T: wire::Wire>(data: T) -> Reply {
    Ok(Frame(write_response(&Ok::<_, ()>(data))))
}

impl wire::Wire for cli::Diagnostic {
    fn send(&self, out: &mut wire::Output<'_>) -> Result<(), ()> {
        out.object(|row| {
            row.field("message", &self.p_message)?;
            row.field("status", &self.p_status)?;
            row.field("stderr", &self.p_stderr)
        })
    }
}

fn diagnostic(error: cli::Diagnostic) -> Reply {
    reply(error)
}

const MAX_WIRE: usize = 3 * 1024 * 1024;
const MAX_HANDLES: usize = 4096;
const MAX_ITEMS: usize = 16_384;
const MAX_TEXT: usize = 131_072;

#[derive(Clone)]
enum Object {
    Hasher(hash::Blake3),
    Document(settings::Document),
    Query(settings::Query),
    Pattern(regex::rv_Pattern),
    Json(Arc<crate::json::Value>),
    Code(qr::Code),
    Picture(Image),
    Identifier(uuid::Value),
    Address(crate::url::Value),
    Color(color::Value),
    Gradient(color::Gradient),
    Arg(cli::Argument),
    Command(cli::Command),
    Matches(cli::Matches),
    Options(crate::docopt::Matches),
    Series(crate::stats::Series),
    BytePattern(regex::rv_BytePattern),
    Sound(Arc<crate::clips::Clip>),
    Stream(crate::sdl::Stream),
    AudioStream(crate::sdl::AudioStream),
}

thread_local! {
    static OCTETS: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static REQUEST: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static RESPONSE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OBJECTS: RefCell<Vec<Object>> = const { RefCell::new(Vec::new()) };
}

fn save(object: Object) -> Reply {
    reply(save_index(object)?)
}

fn save_index(object: Object) -> Result<usize, String> {
    OBJECTS.with_borrow_mut(|items| {
        if items.len() >= MAX_HANDLES {
            return Err("playground SDK object limit reached".into());
        }
        let id = items.len();
        items.push(object);
        Ok(id)
    })
}

fn get(value: &Value) -> Result<Object, String> {
    let index = value
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or("expected SDK handle")?;
    lookup(index)
}

fn lookup(index: usize) -> Result<Object, String> {
    OBJECTS
        .with_borrow(|items| items.get(index).cloned())
        .ok_or("unknown SDK handle".into())
}

macro_rules! handle {
    ($arg:expr, $kind:ident) => {
        match get($arg)? {
            Object::$kind(item) => item,
            _ => return Err(concat!("expected SDK ", stringify!($kind)).into()),
        }
    };
}

#[path = "data.rs"]
mod extended;
#[path = "sdl.rs"]
mod sdl_calls;
#[path = "sounds.rs"]
mod sounds;
#[path = "buffers.rs"]
mod buffers;
#[path = "strings.rs"]
mod text_calls;

fn string(value: &Value) -> Result<&str, String> {
    value.as_str().ok_or("expected text".into())
}

fn text(value: &Value) -> Result<String, String> {
    string(value).map(str::to_owned)
}

fn number(value: &Value) -> Result<u64, String> {
    string(value)?
        .parse()
        .map_err(|_| "expected an unsigned integer".into())
}

fn signed(value: &Value) -> Result<i64, String> {
    string(value)?.parse().map_err(|_| "expected an i64".into())
}

fn flag(value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or("expected a boolean".into())
}

fn real(value: &Value) -> Result<f64, String> {
    string(value)?
        .parse()
        .map_err(|_| "expected a double".into())
}

// Byte arguments share a bounded payload beside the JSON header. Its
// offsets describe this call only. The RustV value gets its own snapshot.
fn bytes(value: &Value) -> Result<Arc<[u8]>, String> {
    // Nested CSV fields are still represented as strings.
    if let Some(encoded) = value.as_str() {
        return ready(crate::encoding::rv_unhex(encoded.to_owned()));
    }
    let [begin, end] = value.as_array().unwrap_or_default() else {
        return Err("expected a byte range".into());
    };
    let offset = |n: &Value| n.as_u64().and_then(|v| usize::try_from(v).ok()).ok_or("invalid SDK byte range");
    let (begin, end) = (offset(begin)?, offset(end)?);
    if end.saturating_sub(begin) > MAX_TEXT {
        return Err("byte buffer exceeds 128 KiB".into());
    }
    OCTETS.with_borrow(|buf| {
        buf.get(begin..end).map(Arc::from).ok_or_else(|| "invalid SDK byte range".into())
    })
}

// Write after consuming every argument. Only byte-returning bindings
// interpret the reply as a byte count, including a successful empty result.
fn byte_reply(value: impl AsRef<[u8]>) -> Reply {
    reply(store_bytes(value)?)
}

fn store_bytes(value: impl AsRef<[u8]>) -> Result<usize, String> {
    let data = value.as_ref();
    if data.len() > MAX_TEXT {
        return Err("byte buffer exceeds 128 KiB".into());
    }
    OCTETS.with_borrow_mut(|buf| {
        buf.clear();
        buf.extend_from_slice(data);
    });
    Ok(data.len())
}

#[no_mangle]
pub extern "C" fn sdk_octets(size: usize) -> *mut u8 {
    // Two input buffers suffice for pixel patches and audio mixing.
    if size > MAX_TEXT * 2 {
        return std::ptr::null_mut();
    }
    OCTETS.with_borrow_mut(|buf| {
        buf.resize(size, 0);
        buf.as_mut_ptr()
    })
}

fn strings(value: &Value) -> Result<Vec<String>, String> {
    value
        .as_array()
        .ok_or("expected a list")?
        .iter()
        .map(text)
        .collect()
}

fn integers(value: &Value) -> Result<RvList<u64>, String> {
    let items = value.as_array().ok_or("expected integer list")?;
    Ok(RvList::from_vec(
        items.iter().map(number).collect::<Result<_, _>>()?,
    ))
}

// The generated RustV encoder uses only value operations. Poll it here so
// nested CSV cells and optional binary fields can share the same conversion.
fn wire_ip(ip: crate::url::Ip) -> (String, u64, String) {
    (ip.p_text, ip.p_version, wire_hex(ip.p_octets))
}

fn ip_input(value: &Value) -> Result<crate::url::Ip, String> {
    let Some([name, version, octets]) = value.as_array() else {
        return Err("expected an IP address".into());
    };
    Ok(crate::url::Ip {
        p_text: text(name)?,
        p_version: number(version)?,
        p_octets: bytes(octets)?,
    })
}

fn network_input(value: &Value) -> Result<crate::url::Network, String> {
    let Some([name, address, prefix, first, last]) = value.as_array() else {
        return Err("expected an IP network".into());
    };
    Ok(crate::url::Network {
        p_text: text(name)?,
        p_address: ip_input(address)?,
        p_prefix: number(prefix)?,
        p_first: ip_input(first)?,
        p_last: ip_input(last)?,
    })
}

fn wire_hex(data: impl Into<Arc<[u8]>>) -> String {
    ready(async { Ok(crate::encoding::rv_hex(data.into()).await) })
        .expect("hex encoding has no suspension points")
}

fn run(request: &[u8]) -> Reply {
    let message = crate::json_scan::rustv::rv_parse_bytes(Arc::from(request))?;
    let op = string(&message[0])?;
    ready(dispatch(op, &message))
}

fn ready<T>(work: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    let mut context = Context::from_waker(Waker::noop());
    let mut response = std::pin::pin!(work);
    match response.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => Err("this SDK call requires a native scheduler".into()),
    }
}

#[no_mangle]
pub extern "C" fn sdk_request(size: usize) -> *mut u8 {
    if size > MAX_WIRE {
        return std::ptr::null_mut();
    }
    OCTETS.with_borrow_mut(Vec::clear);
    request_buffer(size)
}

fn request_buffer(size: usize) -> *mut u8 {
    REQUEST.with_borrow_mut(|input| {
        input.resize(size, 0);
        input.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn sdk_run() -> usize {
    match REQUEST.with_borrow(|request| run(request)) {
        Ok(Frame(size)) => size,
        Err(reason) => write_response(&Err::<(), _>(reason)),
    }
}

// Frames arrive as RGBA bytes. Preserve the normal image limits and handle
// ownership, while avoiding a pair of hex strings for every snapshot.
// Negative results give the byte count of a JSON error in RESPONSE.
#[no_mangle]
pub extern "C" fn image_upload(w: usize, h: usize) -> i32 {
    let result = REQUEST.with_borrow(|data| {
        let (w, h) = raster::size(w as u64, h as u64)?;
        let image = Image::from_rgba(w.into(), h.into(), data)?;
        save_index(Object::Picture(image))
    });
    match result {
        Ok(index) => index as i32,
        Err(message) => -(write_response(&message) as i32),
    }
}

fn send_image(image: Image) -> i32 {
    let (w, h, bytes) = image.rgba_pixels();
    RESPONSE.with_borrow_mut(|out| *out = bytes);
    ((w << 16) | h) as i32
}

// A decoded sprite lives in the interpreter. Keep intermediate images out
// of the SDK handle table, just as for indexed sprites.
#[no_mangle]
pub extern "C" fn sprite_decode() -> i32 {
    match REQUEST.with_borrow(|data| crate::raster::decode_bytes(data)) {
        Ok(image) => send_image(image),
        Err(message) => -(write_response(&message) as i32),
    }
}

#[no_mangle]
pub extern "C" fn image_download(index: usize) -> i32 {
    match lookup(index) {
        Ok(Object::Picture(image)) => send_image(image),
        Ok(_) => -(write_response(&"expected SDK Picture") as i32),
        Err(message) => -(write_response(&message) as i32),
    }
}

// One RGBA palette followed by byte-aligned rows. The caller receives
// expanded sprite bytes without using a slot in the image handle table.
#[no_mangle]
pub extern "C" fn sprite_indexed(w: u32, h: u32, bits: u32, low: u32, entries: u32) -> i32 {
    let result = REQUEST.with_borrow(|bytes| {
        if !(1..=256).contains(&entries) || bytes.len() < entries as usize * 4 {
            return Err("expected a palette of 1 to 256 RGBA colors".into());
        }
        let spec = crate::sdl::IndexSpec {
            p_bits: bits.into(),
            p_order: match low {
                0 => "msb".into(),
                1 => "lsb".into(),
                _ => return Err("invalid bit order".into()),
            },
        };
        let (colors, data) = bytes.split_at(entries as usize * 4);
        crate::sdl::index::rgba(data, w.into(), h.into(), &spec, colors)
    });
    match result {
        Ok(pixels) => {
            let count = pixels.len() as i32;
            RESPONSE.with_borrow_mut(|out| *out = pixels);
            count
        }
        Err(message) => -(write_response(&message) as i32),
    }
}

// Sprites made with lantern.freeze can be as large as the canvas.
const CANVAS_PIXELS: usize = 524288;

fn canvas_size(w: u64, h: u64) -> bool {
    (1..=1024).contains(&w) && (1..=1024).contains(&h) && w * h <= CANVAS_PIXELS as u64
}

// A compact light table followed by the worker's RGBA bytes. Keep the
// browser's original surface unchanged unless the entire pass succeeds.
#[no_mangle]
pub extern "C" fn frame_pass(
    w: usize, h: usize, mode: u32, ambient: u32,
    saturation: f32, vignette: f32, scanlines: f32,
) -> i32 {
    use crate::light_pass::Pass;
    let result = REQUEST.with_borrow_mut(|wire| -> Result<u64, String> {
        if !canvas_size(w as u64, h as u64) || wire.len() < w * h * 4 {
            return Err("invalid lighting dimensions".into());
        }
        let offset = wire.len() - w * h * 4;
        let (lamps, rgba) = wire.split_at_mut(offset);
        let pass = match mode {
            0 => Pass::Lighting { lamps, ambient: u64::from(ambient), glow: false },
            1 => Pass::Lighting { lamps, ambient: 0, glow: true },
            2 if lamps.is_empty() => Pass::Grade { saturation, vignette, scanlines },
            _ => return Err("invalid lighting pass".into()),
        };
        let mut pixels: Vec<_> = rgba.chunks_exact(4)
            .map(|p| u32::from_be_bytes([p[3], p[0], p[1], p[2]]))
            .collect();
        let work = pass.apply(&mut pixels, (w, h), (w, h))?;
        for (dest, pixel) in rgba.chunks_exact_mut(4).zip(pixels) {
            dest.copy_from_slice(&pixel.rotate_left(8).to_be_bytes());
        }
        Ok(work)
    });
    match result {
        Ok(work) => work as i32,
        Err(message) => -(write_response(&message) as i32),
    }
}

#[no_mangle]
pub extern "C" fn mesh_request(size: usize) -> *mut u8 {
    // Largest canvas, texture, vertex stream and index stream together.
    if size > 8 * CANVAS_PIXELS + 4096 * 24 + 12288 * 8 {
        return std::ptr::null_mut();
    }
    OCTETS.with_borrow_mut(Vec::clear);
    request_buffer(size)
}

#[no_mangle]
pub extern "C" fn sprite_mesh(
    w: usize, h: usize, sw: usize, sh: usize, vertices: usize, indices: usize,
) -> i32 {
    let result = REQUEST.with_borrow_mut(|wire| -> Result<usize, String> {
        if !canvas_size(w as u64, h as u64) || !canvas_size(sw as u64, sh as u64)
            || vertices > 4096 || indices > 12288
            || wire.len() != vertices * 24 + indices * 8 + 4 * (w * h + sw * sh) {
            return Err("invalid mesh dimensions".into());
        }
        let (v, rest) = wire.split_at_mut(vertices * 24);
        let (i, rest) = rest.split_at_mut(indices * 8);
        let (sprite, frame) = rest.split_at_mut(sw * sh * 4);
        crate::sdl::mesh::rgba(v, i, (sprite, sw, sh), (frame, w, h))
    });
    match result {
        Ok(work) => work as i32,
        Err(message) => -(write_response(&message) as i32),
    }
}

#[no_mangle]
pub extern "C" fn sprite_rotate(w: usize, h: usize, degrees: f32, smooth: u32) -> usize {
    // Sprites live in the interpreter. Reuse the wire buffers for their
    // pixels so a rotating sprite consumes no persistent image handles.
    let filter = if smooth == 0 { "nearest" } else { "linear" };
    let result = REQUEST.with_borrow(|input| {
        crate::sdl::rotate_checked(input, w, h, degrees, filter, canvas_size)
    });
    match result {
        Ok((width, height, pixels)) => {
            RESPONSE.with_borrow_mut(|out| *out = pixels);
            (width << 16) | height
        }
        Err(_) => 0,
    }
}

#[no_mangle]
pub extern "C" fn replay_decode(width: u32, height: u32) -> usize {
    let tape = REQUEST.with_borrow(|input| replay::read(input, width, height));
    write_response(&tape)
}

fn write_response<T: wire::Wire>(answer: &T) -> usize {
    RESPONSE.with_borrow_mut(|out| {
        wire::encode(out, answer);
        out.len()
    })
}

#[no_mangle]
pub extern "C" fn sdk_response() -> *const u8 {
    RESPONSE.with_borrow(|out| out.as_ptr())
}

// A span is three little-endian u16 values (x, row, length). The largest
// permitted canvas needs at most 1024 rows × 64 spans × 6 bytes. Reuse the
// response buffer and send JSON only for error messages.
fn polygon_spans(width: u32, height: u32, points: &[crate::polygons::Point]) -> i32 {
    let result = RESPONSE.with_borrow_mut(|bytes| -> Result<i32, String> {
        if !(1..=1024).contains(&width) || !(1..=1024).contains(&height) || width * height > 524288 {
            return Err("invalid playground canvas".into());
        }
        bytes.clear();
        crate::polygons::fill(points, width as i32, height as i32, |x, y, length| {
            for value in [x, y, length] {
                bytes.extend_from_slice(&(value as u16).to_le_bytes());
            }
        })?;
        Ok(bytes.len() as i32)
    });
    result.unwrap_or_else(|message| -(write_response(&message) as i32))
}

#[no_mangle]
pub extern "C" fn radial_spans(
    width: u32, height: u32, x: f32, y: f32, count: u32, radius: f32, angle: f32, star: u32,
) -> i32 {
    match crate::polygons::radial([x, y], count.into(), radius, angle, star != 0) {
        Ok(points) => polygon_spans(width, height, &points),
        Err(message) => -(write_response(&message) as i32),
    }
}

#[no_mangle]
pub extern "C" fn outline_spans(width: u32, height: u32) -> i32 {
    REQUEST.with_borrow(|wire| {
        if wire.len() % 8 != 0 || wire.len() > 128 * 8 {
            return -(write_response(&"a filled outline needs 3 to 128 vertices") as i32);
        }
        let mut points = [[0.0; 2]; 128];
        for (point, pair) in points.iter_mut().zip(wire.chunks_exact(8)) {
            point[0] = f32::from_le_bytes(pair[..4].try_into().unwrap());
            point[1] = f32::from_le_bytes(pair[4..].try_into().unwrap());
        }
        polygon_spans(width, height, &points[..wire.len() / 8])
    })
}

// Both samplers return five little-endian floats per path. Continuous
// emitters append an RGB word and the time within the particle's life.
// The wire format is independent of Rust record layout or alignment.
fn write_path(out: &mut Vec<u8>, pos: crate::art::rv_Vec2, tail: crate::art::rv_Vec2, radius: f32) {
    for value in [pos.p_x, pos.p_y, tail.p_x, tail.p_y, radius] {
        out.extend_from_slice(&value.to_le_bytes());
    }
}

#[no_mangle]
pub extern "C" fn spark_points(
    x: f32,
    y: f32,
    seed: u64,
    count: u64,
    duration: f32,
    speed: f32,
    gravity: f32,
    direction: f32,
    spread: f32,
    radius: f32,
    age: f32,
) -> i32 {
    let effect = crate::art::rv_Burst {
        p_origin: crate::art::rv_Vec2 { p_x: x, p_y: y },
        p_color: 0, // The caller chooses the paint when it draws each point.
        p_seed: seed,
        p_count: count,
        p_duration: duration,
        p_speed: speed,
        p_gravity: gravity,
        p_direction: direction,
        p_spread: spread,
        p_radius: radius,
    };
    let points = match ready(crate::art::rv_sparks(effect, age)) {
        Ok(points) => points,
        Err(reason) => return -(write_response(&reason) as i32),
    };
    RESPONSE.with_borrow_mut(|out| {
        out.clear();
        out.reserve(points.len() * 20);
        for point in points.as_slice() {
            write_path(out, point.p_position, point.p_tail, point.p_radius);
        }
        out.len() as i32
    })
}

#[no_mangle]
pub extern "C" fn emitter_points(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    vx: f32,
    vy: f32,
    sx: f32,
    sy: f32,
    gravity: f32,
    duration: f32,
    radius: f32,
    color: u64,
    end_color: u64,
    count: u64,
    seed: u64,
    seconds: f32,
) -> i32 {
    let vector = |p_x, p_y| crate::art::rv_Vec2 { p_x, p_y };
    let effect = crate::art::rv_Emitter {
        p_origin: vector(x, y),
        p_area: vector(width, height),
        p_velocity: vector(vx, vy),
        p_scatter: vector(sx, sy),
        p_gravity: gravity,
        p_duration: duration,
        p_radius: radius,
        p_color: color,
        p_end_color: end_color,
        p_count: count,
        p_seed: seed,
    };
    let points = match ready(crate::art::rv_particles(effect, seconds)) {
        Ok(points) => points,
        Err(reason) => return -(write_response(&reason) as i32),
    };
    RESPONSE.with_borrow_mut(|out| {
        out.clear();
        out.reserve(points.len() * 28);
        for point in points.as_slice() {
            write_path(out, point.p_position, point.p_tail, point.p_radius);
            out.extend_from_slice(&(point.p_color as u32).to_le_bytes());
            out.extend_from_slice(&point.p_phase.to_le_bytes());
        }
        out.len() as i32
    })
}

// The worker evaluates arbitrary RustV keys and assigns ordered ranks.
// Keep user records in the worker. Pass indices through the compiled seq
// library and return group sizes and positions in little-endian u16s.
#[no_mangle]
pub extern "C" fn sequence_groups(mode: u32) -> i32 {
    let Some(ranks) = REQUEST.with_borrow(|input| {
        if input.len() > 2 * MAX_ITEMS || input.len() % 2 != 0 {
            return None;
        }
        Some(input.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>())
    }) else { return -1 };
    let positions = RvList::from_vec((0..ranks.len() as u16).collect());
    let key = async |i: u16| ranks[i as usize];
    let Ok(bytes) = ready(async {
        let mut out = Vec::new();
        match mode {
            0 => {
                let first = crate::seq::rv_unique_by(positions, key).await;
                for &i in first.as_slice() { out.extend_from_slice(&i.to_le_bytes()); }
            }
            1 => {
                let counts = crate::seq::rv_count_by(positions, key).await;
                for &n in counts.as_map().values() { out.extend_from_slice(&(n as u16).to_le_bytes()); }
            }
            2 => {
                let groups = crate::seq::rv_group_by(positions, key).await;
                for group in groups.as_map().values() {
                    out.extend_from_slice(&(group.len() as u16).to_le_bytes());
                    for &i in group.as_slice() { out.extend_from_slice(&i.to_le_bytes()); }
                }
            }
            _ => return Err("unknown sequence operation".into()),
        }
        Ok(out)
    }) else { return -1 };
    let size = bytes.len();
    RESPONSE.with_borrow_mut(|out| *out = bytes);
    size as i32
}

// Both the neighbor count and the route search consume a row-major mask.
// Any user callback has finished before we borrow the shared request.
fn grid_mask(width: u32) -> Option<crate::grid::rv_Grid<bool>> {
    let w = width as usize;
    REQUEST.with_borrow(|mask| {
        if w == 0 || mask.is_empty() || mask.len() > MAX_ITEMS || mask.len() % w != 0 {
            return None;
        }
        Some(crate::grid::rv_Grid {
            p_width: w as u64,
            p_height: (mask.len() / w) as u64,
            p_cells: RvList::from_vec(mask.iter().map(|&b| b != 0).collect()),
        })
    })
}

#[no_mangle]
pub extern "C" fn grid_neighbor_counts(width: u32) -> i32 {
    let Some(board) = grid_mask(width) else {
        return -1;
    };
    let Ok(counts) = ready(crate::grid::rv_neighbor_counts(board, true)) else {
        return -1;
    };
    RESPONSE.with_borrow_mut(|out| {
        out.clear();
        out.extend(counts.p_cells.as_slice().iter().map(|&n| n as u8));
        out.len() as i32
    })
}

// Under MAX_ITEMS all reachable distances fit below u16::MAX. Reserve
// that value for cells that have no route and return 0 for a blocked goal.
#[no_mangle]
pub extern "C" fn grid_routes_to(width: u32, x: u32, y: u32) -> i32 {
    let Some(board) = grid_mask(width) else { return -1; };
    let goal = crate::grid::rv_Cell { p_x: x as u64, p_y: y as u64 };
    let Ok(field) = ready(async { Ok(crate::grid::rv_routes_to(board, goal).await) }) else {
        return -1;
    };
    let Some(routes) = field else { return 0; };
    RESPONSE.with_borrow_mut(|out| {
        out.clear();
        for &cost in routes.p_distances.p_cells.as_slice() {
            out.extend_from_slice(&(cost as u16).to_le_bytes());
        }
        out.len() as i32
    })
}

// Each cell carries a local equality class. Run the same RustV breadth-first
// search as native games. A seed of -1 requests the whole partition. Both
// class IDs and returned row-major indices fit in u16 under MAX_ITEMS.
#[no_mangle]
pub extern "C" fn grid_regions(width: u32, seed: i32) -> i32 {
    let width = width as usize;
    let Some(board) = REQUEST.with_borrow(|input| {
        let count = input.len() / 2;
        if width == 0 || count == 0 || count > MAX_ITEMS || input.len() % 2 != 0
            || count % width != 0 || seed < -1 || seed >= count as i32
        {
            return None;
        }
        let cells = input.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        Some(crate::grid::rv_Grid {
            p_width: width as u64,
            p_height: (count / width) as u64,
            p_cells: RvList::from_vec(cells),
        })
    }) else {
        return -1;
    };
    let w = board.p_width;
    let Ok(groups) = ready(async {
        if seed == -1 {
            Ok(crate::grid::rv_regions(board).await)
        } else {
            let i = seed as u64;
            let group = crate::grid::rv_region(board, i % w, i / w).await;
            Ok(RvList::from_vec(vec![group]))
        }
    }) else {
        return -1;
    };
    RESPONSE.with_borrow_mut(|out| {
        out.clear();
        for group in groups.as_slice() {
            out.extend_from_slice(&(group.len() as u16).to_le_bytes());
            for cell in group.as_slice() {
                out.extend_from_slice(&((cell.p_y * w + cell.p_x) as u16).to_le_bytes());
            }
        }
        out.len() as i32
    })
}

// Keep high-frequency scalar sampling off the JSON path. The WebAssembly
// i64 boundary carries all seed and index bits without conversion to Number.
#[no_mangle]
pub extern "C" fn random_bits(seed: u64, index: u64) -> u64 {
    seeded::draws::rv_int_at(seed, index)
}

#[no_mangle]
pub extern "C" fn random_unit(seed: u64, index: u64) -> f32 {
    seeded::draws::rv_unit_at(seed, index)
}

#[no_mangle]
pub extern "C" fn random_below(seed: u64, index: u64, limit: u64) -> u64 {
    seeded::draws::rv_below_at(seed, index, limit).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn random_noise(seed: u64, x: f32, y: f32) -> f32 {
    seeded::draws::rv_noise(seed, x, y)
}

async fn dispatch(op: &str, v: &Value) -> Reply {
    let a = &v[1];
    let b = &v[2];
    let c = &v[3];
    match op {
        _ if op.starts_with("bytes.") => buffers::dispatch(op, v).await,
        "restore-saves" => reply(crate::storage::restore(Some(string(a)?))),
        "take-saves" => reply(crate::storage::take_changes()),
        "storage.persistent" => reply(crate::storage::rv_persistent().await),
        "storage.load" => reply(crate::storage::rv_load(text(a)?, text(b)?).await?),
        "storage.load_versioned" => reply(
            crate::storage::rv_load_versioned(text(a)?, text(b)?, number(c)?)
                .await?
                .map(|save| (save.p_version.to_string(), save.p_data))
        ),
        "storage.replace_versioned" => {
            let expected = if c.is_null() {
                None
            } else {
                Some(crate::storage::Save { p_version: number(&c[0])?, p_data: text(&c[1])? })
            };
            reply(crate::storage::rv_replace_versioned(
                text(a)?, text(b)?, expected, number(&v[4])?, text(&v[5])?,
            ).await?)
        }
        "storage.save_versioned" => {
            crate::storage::rv_save_versioned(text(a)?, text(b)?, number(c)?, text(&v[4])?).await?;
            reply(())
        }
        "storage.keys" => reply(crate::storage::rv_keys(text(a)?)
            .await?
            .elements()
            .collect::<Vec<_>>()),
        "storage.save" => {
            crate::storage::rv_save(text(a)?, text(b)?, text(c)?).await?;
            reply(())
        }
        "storage.best" => reply(crate::storage::rv_best(text(a)?, text(b)?, number(c)?)
            .await?
            .to_string()),
        "storage.remove" => reply(crate::storage::rv_remove(text(a)?, text(b)?).await?),
        "random.order" => {
            let size = number(a)?;
            if size > 16384 {
                return Err("the playground supports up to 16384 items".into());
            }
            reply(seeded::draws::rv__order(size, number(b)?, number(c)?).into_vec())
        }
        "random.weighted_index" => reply(
            seeded::rv_weighted_index(integers(a)?, number(b)?, number(c)?).await?
        ),
        "random.tile_noise" => reply(seeded::rv_tile_noise(
            number(a)?, real(b)? as f32, real(c)? as f32, number(&v[4])?, number(&v[5])?
        ).await?),
        "random.fractal_noise" => reply(seeded::rv_fractal_noise(
            number(a)?, real(b)? as f32, real(c)? as f32, number(&v[4])?
        ).await?),
        "encoding.sha1" => reply(crate::encoding::digests::rustv::rv_sha1(bytes(a)?)),
        "encoding.sha256" => reply(crate::encoding::digests::rustv::rv_sha256(bytes(a)?)),
        "encoding.hex" => reply(crate::encoding::rv_hex(bytes(a)?).await),
        "encoding.hex_upper" => reply(crate::encoding::rv_hex_upper(bytes(a)?).await),
        "encoding.decode_utf16" => reply(crate::encoding::rv_decode_utf16(
            bytes(a)?, flag(b)?, number(c)?
        ).await),
        "encoding.u64_le" => byte_reply(crate::encoding::rv_u64_le(number(a)?).await),
        "encoding.uint_le" => byte_reply(crate::encoding::rv_uint_le(number(a)?, number(b)?).await?),
        "encoding.uint_be" => byte_reply(crate::encoding::rv_uint_be(number(a)?, number(b)?).await?),
        "encoding.read_uint_le" => reply(crate::encoding::rv_read_uint_le(
            bytes(a)?, number(b)?, number(c)?
        ).await.map(|n| n.to_string())),
        "encoding.read_uint_be" => reply(crate::encoding::rv_read_uint_be(
            bytes(a)?, number(b)?, number(c)?
        ).await.map(|n| n.to_string())),
        "encoding.hex_int" => reply(crate::encoding::rv_hex_int(number(a)?).await),
        "encoding.unhex" => byte_reply(crate::encoding::rv_unhex(text(a)?).await?),
        "encoding.base64" => reply(crate::encoding::rv_base64(bytes(a)?).await),
        "encoding.decode64" => byte_reply(crate::encoding::rv_decode64(text(a)?).await?),
        "crypto.hmac_sha256" => reply(wire_hex(
            crate::crypto::rv_hmac_sha256(bytes(a)?, bytes(b)?).await
        )),
        "crypto.verify_hmac_sha256" => reply(
            crate::crypto::rv_verify_hmac_sha256(bytes(a)?, bytes(b)?, bytes(c)?).await
        ),
        "crypto.hkdf_sha256" => reply(wire_hex(
            crate::crypto::rv_hkdf_sha256(bytes(a)?, bytes(b)?, bytes(c)?, number(&v[4])?).await?
        )),
        "hash.adler32" => reply(hash::rv_adler32(bytes(a)?).await),
        "hash.crc32" => reply(hash::rv_crc32(bytes(a)?).await),
        "hash.adler32_append" => reply(hash::rv_adler32_append(number(a)?, bytes(b)?).await),
        "hash.crc32_append" => reply(hash::rv_crc32_append(number(a)?, bytes(b)?).await),
        "hash.blake3" => save(Object::Hasher(hash::rv_blake3().await)),
        "hash.keyed" => save(Object::Hasher(hash::rv_keyed(bytes(a)?).await?)),
        "hash.derive_key" => save(Object::Hasher(hash::rv_derive_key(text(a)?).await)),
        "hash.update" => save(Object::Hasher(
            hash::rv_update(handle!(a, Hasher), bytes(b)?).await,
        )),
        "hash.digest" => reply(wire_hex(
            hash::rv_digest(handle!(a, Hasher)).await
        )),
        "hash.output" => {
            let size = number(c)?;
            if size > MAX_TEXT as u64 {
                return Err("playground hash output exceeds 128 KiB".into());
            }
            reply(wire_hex(
                hash::rv_output(handle!(a, Hasher), number(b)?, size).await?
            ))
        }
        "hash.equal" => reply(hash::rv_equal(bytes(a)?, bytes(b)?).await),
        "json.f32" => {
            let value = string(a)?.parse::<f32>().map_err(|e| e.to_string())?;
            reply(crate::json_scan::rustv::rv__number(value.to_bits().into(), true))
        }
        "json.f64" => {
            let value = string(a)?.parse::<f64>().map_err(|e| e.to_string())?;
            reply(crate::json_scan::rustv::rv__number(value.to_bits(), false))
        }
        "toml.is_table_at" => reply(
            settings::rv_is_table_at(text(a)?, RvList::new(strings(b)?)).await?
        ),
        "toml.edit_table" => {
            let items = v[5].as_array().ok_or("expected JSON values")?;
            if items.len() > MAX_ITEMS {
                return Err("too many TOML fields".into());
            }
            // Several handles may refer to the same large object. Bound the
            // expanded payload before copying each value into the SDK list.
            let mut remaining = MAX_TEXT;
            let mut values = Vec::with_capacity(items.len());
            for item in items {
                let value = handle!(item, Json);
                remaining = remaining
                    .checked_sub(crate::json::rv_encode((*value).clone()).await.len())
                    .ok_or("TOML patch values exceed the playground limit")?;
                values.push((*value).clone());
            }
            reply(
                settings::rv_edit_table(
                    text(a)?,
                    RvList::new(strings(b)?),
                    text(c)?,
                    RvList::new(strings(&v[4])?),
                    RvList::new(values),
                    flag(&v[6])?,
                )
                .await?
            )
        }
        "toml.restore_entry" => reply(
            settings::rv_restore_entry(text(a)?, text(b)?, text(c)?, text(&v[4])?).await?
        ),
        "toml.document" => save(Object::Document(settings::rv_document(text(a)?).await?)),
        "toml.query" => save(Object::Query(settings::rv_query(text(a)?).await?)),
        "toml.key" => save(Object::Query(
            settings::rv_key(handle!(a, Query), text(b)?).await?,
        )),
        "toml.index" => save(Object::Query(
            settings::rv_index(handle!(a, Query), number(b)?).await?,
        )),
        "toml.render" => reply(settings::rv_render(handle!(a, Document)).await),
        "toml.get_text" => reply(
            settings::rv_get_text(handle!(a, Document), handle!(b, Query)).await
        ),
        "toml.get_json" => reply(
            settings::rv_get_json(handle!(a, Document), handle!(b, Query)).await?
        ),
        "toml.fragment" => reply(
            settings::rv_fragment(handle!(a, Document), handle!(b, Query)).await
        ),
        "toml.remove" => save(Object::Document(
            settings::rv_remove(handle!(a, Document), handle!(b, Query)).await?,
        )),
        "toml.set_json" => save(Object::Document(
            settings::rv_set_json(
                handle!(a, Document),
                handle!(b, Query),
                (*handle!(c, Json)).clone(),
            )
            .await?,
        )),
        "toml.set_text" => save(Object::Document(
            settings::rv_set_text(handle!(a, Document), handle!(b, Query), text(c)?).await?,
        )),
        "json.encode" => reply(crate::json::rv_encode((*handle!(a, Json)).clone()).await),
        "json.encode_pretty" => {
            let value = (*handle!(a, Json)).clone();
            let (text, _) = crate::json_scan::rustv::rv__json_text(
                value, MAX_WIRE as u64, true, true,
            ).ok_or("SDK result exceeds playground memory limit")?;
            reply(text)
        }
        "toml.parse" => checked_json(settings::rv_parse(text(a)?).await?),
        "regex.escape" => reply(crate::regex_text::rv_escape(text(a)?).await),
        "url.parse" => save(Object::Address(crate::url::rv_parse(text(a)?).await?)),
        "url.resolve" => save(Object::Address(
            crate::url::rv_resolve(handle!(a, Address), text(b)?).await?,
        )),
        "url.equal" => reply(handle!(a, Address) == handle!(b, Address)),
        "url.text" => reply(crate::url::rv_text(handle!(a, Address)).await),
        "url.host" => reply(crate::url::rv_host(handle!(a, Address)).await),
        "url.scoped" => reply(
            crate::url::rv_scoped(text(a)?, text(b)?, text(c)?).await?
        ),
        "url.segment" => reply(crate::url::rv_segment(text(a)?).await),
        "url.decode_segment" => reply(crate::url::rv_decode_segment(text(a)?).await?),
        "url.ip" => reply(crate::url::rv_ip(text(a)?).await.map(wire_ip)),
        "url.network" => reply(crate::url::rv_network(text(a)?).await.map(|net| {
            (net.p_text, wire_ip(net.p_address), net.p_prefix, wire_ip(net.p_first), wire_ip(net.p_last))
        })),
        "url.contains_ip" => reply(
            crate::url::rv_contains_ip(network_input(a)?, ip_input(b)?).await
        ),
        "url.contains_network" => reply(
            crate::url::rv_contains_network(network_input(a)?, network_input(b)?).await
        ),
        "math.fixed64" => reply(crate::math::rv_fixed64(real(a)?, number(b)?).await),
        _ if op.starts_with("text.") => text_calls::dispatch(op, v).await,
        _ if op.starts_with("stats.")
            || op.starts_with("docopt.")
            || op.starts_with("csv.")
            || matches!(op, "regex.compile_bytes" | "regex.matches_bytes" | "regex.replace_bytes") =>
        {
            extended::dispatch(op, v).await
        }
        _ if op.starts_with("cli.") => command(op, v).await,
        _ if op.starts_with("sdl.") => sdl_calls::dispatch(op, v).await,
        "lantern.sound" | "lantern.pcm" | "lantern.pitch" | "lantern.note" | "lantern.melody"
        | "lantern.sound_info" | "lantern.waveform" | "lantern.sound_slice" | "lantern.sound_wav"
        | "mix-voices" | "preview-melody" => sounds::dispatch(op, v).await,
        _ if op.starts_with("color.") => colors(op, v).await,
        _ if op.starts_with("uuid.") => identifiers(op, v).await,
        _ if op.starts_with("qr.")
            || op.starts_with("raster.")
            || op.starts_with("image")
            || op == "lantern.pixel_art" =>
        {
            pictures(op, v).await
        }
        _ => data(op, v),
    }
}

async fn identifiers(op: &str, v: &Value) -> Reply {
    let a = &v[1];
    let save_id = |value| save(Object::Identifier(value));
    let value = match op {
        "uuid.parse" => return save_id(uuid::rv_parse(text(a)?).await?),
        "uuid.namespace" => return save_id(uuid::rv_namespace(text(a)?).await?),
        "uuid.from_bytes" => return save_id(uuid::rv_from_bytes(bytes(a)?).await?),
        "uuid.nil" => return save_id(uuid::rv_nil().await),
        "uuid.max" => return save_id(uuid::rv_max().await),
        _ => handle!(a, Identifier),
    };
    match op {
        "uuid.v3" => save_id(uuid::rv_v3(value, bytes(&v[2])?).await),
        "uuid.v5" => save_id(uuid::rv_v5(value, bytes(&v[2])?).await),
        "uuid.bytes" => reply(wire_hex(uuid::rv_bytes(value).await)),
        "uuid.hyphenated" => reply(uuid::rv_hyphenated(value).await),
        "uuid.simple" => reply(uuid::rv_simple(value).await),
        "uuid.urn" => reply(uuid::rv_urn(value).await),
        "uuid.braced" => reply(uuid::rv_braced(value).await),
        "uuid.version" => reply(uuid::rv_version(value).await),
        "uuid.version_name" => reply(uuid::rv_version_name(value).await),
        "uuid.variant" => reply(uuid::rv_variant(value).await),
        "uuid.node" => reply(uuid::rv_node(value).await.map(wire_hex)),
        "uuid.unix_ms" => reply(uuid::rv_unix_ms(value).await.map(|n| n.to_string())),
        "uuid.timestamp" => reply(uuid::rv_timestamp(value)
            .await
            .map(|ts| [ts.p_seconds, ts.p_nanos])),
        "uuid.equal" => reply(value == handle!(&v[2], Identifier)),
        _ => Err("unknown UUID call".into()),
    }
}

async fn command(op: &str, v: &Value) -> Reply {
    let a = &v[1];
    let b = &v[2];
    let c = &v[3];
    let d = &v[4];
    macro_rules! arg {
        () => {
            handle!(a, Arg)
        };
    }
    macro_rules! spec {
        () => {
            handle!(a, Command)
        };
    }
    macro_rules! found {
        () => {
            handle!(a, Matches)
        };
    }
    macro_rules! list {
        () => {
            RvList::from_vec(strings(b)?)
        };
    }
    match op {
        "cli.command" => {
            let mut args = Vec::new();
            for item in d.as_array().ok_or("expected CLI argument list")? {
                args.push(handle!(item, Arg));
            }
            save(Object::Command(
                cli::rv_command(text(a)?, text(b)?, text(c)?, RvList::from_vec(args)).await,
            ))
        }
        "cli.subcommand" => save(Object::Command(
            cli::rv_subcommand(spec!(), handle!(b, Command)).await,
        )),
        "cli.require_command" => save(Object::Command(cli::rv_require_command(spec!()).await)),
        "cli.hidden_command" => save(Object::Command(cli::rv_hidden_command(spec!()).await)),
        "cli.alphabetical" => save(Object::Command(cli::rv_alphabetical(spec!()).await)),
        "cli.command_alias" => save(Object::Command(
            cli::rv_command_alias(spec!(), text(b)?).await,
        )),
        "cli.long_about" => save(Object::Command(cli::rv_long_about(spec!(), text(b)?).await)),
        "cli.author" => save(Object::Command(cli::rv_author(spec!(), text(b)?).await)),
        "cli.after_help" => save(Object::Command(cli::rv_after_help(spec!(), text(b)?).await)),
        "cli.display_name" => save(Object::Command(
            cli::rv_display_name(spec!(), text(b)?).await,
        )),
        "cli.help_template" => save(Object::Command(
            cli::rv_help_template(spec!(), text(b)?).await,
        )),
        "cli.help_width" => save(Object::Command(
            cli::rv_help_width(spec!(), number(b)?).await,
        )),
        "cli.fixed_width" => save(Object::Command(
            cli::rv_fixed_width(spec!(), number(b)?).await,
        )),
        "cli.manpage" => reply(cli::rv_manpage(spec!()).await?),
        "cli.completion" => reply(cli::rv_completion(spec!(), text(b)?).await?),
        "cli.parse" => {
            let argv = RvList::from_vec(strings(b)?.into_iter().map(PathBuf::from).collect());
            match cli::rv_parse(spec!(), argv).await {
                Ok(matches) => save(Object::Matches(matches)),
                Err(err) => diagnostic(err),
            }
        }
        "cli.has" => reply(cli::rv_has(found!(), text(b)?).await),
        "cli.get" => reply(cli::rv_get(found!(), text(b)?).await),
        "cli.get_path" => reply(cli::rv_get_path(found!(), text(b)?).await),
        "cli.get_int" => reply(cli::rv_get_int(found!(), text(b)?)
            .await
            .map(|n| n.to_string())),
        "cli.occurrences" => reply(cli::rv_occurrences(found!(), text(b)?).await),
        "cli.values" => reply(cli::rv_values(found!(), text(b)?)
            .await
            .elements()
            .collect::<Vec<_>>()),
        "cli.numbers" => reply(cli::rv_numbers(found!(), text(b)?)
            .await
            .elements()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()),
        "cli.paths" => reply(cli::rv_paths(found!(), text(b)?)
            .await
            .elements()
            .collect::<Vec<_>>()),
        "cli.selected" => reply(cli::rv_selected(found!()).await),
        "cli.child" => match cli::rv_child(found!(), text(b)?).await {
            Some(child) => save(Object::Matches(child)),
            None => reply(()),
        },
        _ => save(Object::Arg(match op {
            "cli.positional" => cli::rv_positional(text(a)?, text(b)?, text(c)?).await,
            "cli.operand" => cli::rv_operand(text(a)?, text(b)?, text(c)?).await,
            "cli.flag" => cli::rv_flag(text(a)?, text(b)?, text(c)?).await,
            "cli.count" => cli::rv_count(text(a)?, text(b)?, text(c)?).await,
            "cli.value" => cli::rv_value(text(a)?, text(b)?, text(c)?, text(d)?).await,
            "cli.number" => cli::rv_number(text(a)?, text(b)?, text(c)?, text(d)?).await,
            "cli.file" => cli::rv_file(text(a)?, text(b)?, text(c)?, text(d)?).await,
            "cli.required" => cli::rv_required(arg!()).await,
            "cli.nonzero" => cli::rv_nonzero(arg!()).await,
            "cli.range" => cli::rv_range(arg!(), number(b)?, number(c)?).await,
            "cli.repeat" => cli::rv_repeat(arg!()).await,
            "cli.allow_hyphen" => cli::rv_allow_hyphen(arg!()).await,
            "cli.hidden" => cli::rv_hidden(arg!()).await,
            "cli.hide_choices" => cli::rv_hide_choices(arg!()).await,
            "cli.hide_default" => cli::rv_hide_default(arg!()).await,
            "cli.short_only" => cli::rv_short_only(arg!()).await,
            "cli.path_hint" => cli::rv_path_hint(arg!()).await,
            "cli.ignore_case" => cli::rv_ignore_case(arg!()).await,
            "cli.default_value" => cli::rv_default_value(arg!(), text(b)?).await,
            "cli.summary" => cli::rv_summary(arg!(), text(b)?).await,
            "cli.overrides" => cli::rv_overrides(arg!(), text(b)?).await,
            "cli.requires" => cli::rv_requires(arg!(), text(b)?).await,
            "cli.choices" => cli::rv_choices(arg!(), list!()).await,
            "cli.describe_choices" => cli::rv_describe_choices(arg!(), list!()).await,
            "cli.required_unless" => cli::rv_required_unless(arg!(), list!()).await,
            "cli.conflicts" => cli::rv_conflicts(arg!(), list!()).await,
            "cli.alias" => cli::rv_alias(arg!(), text(b)?, text(c)?).await,
            "cli.choice_alias" => cli::rv_choice_alias(arg!(), text(b)?, text(c)?).await,
            "cli.visible_alias" => cli::rv_visible_alias(arg!(), text(b)?, text(c)?).await,
            _ => return Err("unknown command declaration".into()),
        })),
    }
}

async fn pictures(op: &str, v: &Value) -> Reply {
    let a = &v[1];
    let b = &v[2];
    let c = &v[3];
    let d = &v[4];
    macro_rules! code {
        () => {
            handle!(a, Code)
        };
    }
    macro_rules! image {
        () => {
            handle!(a, Picture)
        };
    }
    match op {
        "qr.encode" => save(Object::Code(qr::rv_encode(bytes(a)?, text(b)?).await?)),
        "qr.size" => reply(qr::rv_size(code!()).await),
        "qr.version" => reply(qr::rv_version(code!()).await),
        "qr.level" => reply(qr::rv_level(code!()).await),
        "qr.dark" => reply(qr::rv_dark(code!(), number(b)?, number(c)?).await),
        "qr.image" => save(Object::Picture(
            qr::rv_image(code!(), number(b)?, number(c)?, flag(d)?).await?,
        )),
        "qr.svg" => reply(qr::rv_svg(code!(), number(b)?, flag(c)?).await?),
        "qr.unicode" => reply(qr::rv_unicode(code!(), number(b)?, flag(c)?).await?),
        "qr.read" => reply(qr::rv_read(image!())
            .await?
            .elements()
            .collect::<Vec<_>>()),
        "qr.read_bytes" => reply(qr::rv_read_bytes(image!())
            .await?
            .elements()
            .map(wire_hex)
            .collect::<Vec<_>>()),
        "image_from_pixels" => {
            let (w, h) = raster::size(number(a)?, number(b)?)?;
            save(Object::Picture(
                crate::rv_image_from_pixels(w.into(), h.into(), integers(c)?).await?,
            ))
        }
        "lantern.pixel_art" => save(Object::Picture(
            crate::art::rv_pixel_art(RvList::from_vec(strings(a)?), integers(b)?).await?,
        )),
        "image_width" => reply(crate::rv_image_width(image!()).await),
        "image_height" => reply(crate::rv_image_height(image!()).await),
        "image_pixel" => {
            let source = image!();
            let (x, y) = (number(b)?, number(c)?);
            if x >= crate::rv_image_width(source.clone()).await
                || y >= crate::rv_image_height(source.clone()).await
            {
                return Err("pixel outside image".into());
            }
            reply(crate::rv_image_pixel(source, x, y).await)
        }
        "raster.decode" => save(Object::Picture(raster::rv_decode(bytes(a)?).await?)),
        "raster.decode_svg" => save(Object::Picture(raster::rv_decode_svg(bytes(a)?).await?)),
        "raster.decode_as" => save(Object::Picture(
            raster::rv_decode_as(bytes(a)?, text(b)?).await?,
        )),
        "raster.encode" => byte_reply(raster::rv_encode(image!(), text(b)?).await?),
        "raster.invert" => save(Object::Picture(raster::rv_invert(image!()).await?)),
        "raster.grayscale" => save(Object::Picture(raster::rv_grayscale(image!()).await?)),
        "raster.threshold" => save(Object::Picture(
            raster::rv_threshold(image!(), number(b)?).await?,
        )),
        "raster.tint" => save(Object::Picture(raster::rv_tint(image!(), number(b)?).await?)),
        "raster.pixelate" => save(Object::Picture(
            raster::rv_pixelate(image!(), number(b)?).await?,
        )),
        "raster.blur" => save(Object::Picture(raster::rv_blur(image!(), number(b)?).await?)),
        "raster.overlay" => save(Object::Picture(
            raster::rv_overlay(image!(), handle!(b, Picture), signed(c)?, signed(d)?).await?,
        )),
        "raster.flip" => save(Object::Picture(raster::rv_flip(image!(), flag(b)?).await?)),
        "raster.rotate" => save(Object::Picture(
            raster::rv_rotate(image!(), number(b)?).await?,
        )),
        "raster.thumbnail" => save(Object::Picture(
            raster::rv_thumbnail(image!(), number(b)?, number(c)?).await?,
        )),
        "raster.resize" => save(Object::Picture(
            raster::rv_resize(image!(), number(b)?, number(c)?, text(d)?).await?,
        )),
        "raster.crop" => save(Object::Picture(
            raster::rv_crop(image!(), number(b)?, number(c)?, number(d)?, number(&v[5])?).await?,
        )),
        _ => Err("unknown image operation".into()),
    }
}

// A field edit can refer to the same persistent subtree more than once.
// Charge each occurrence before a later conversion expands shared values.
fn checked_json(value: crate::json::Value) -> Reply {
    use crate::json_scan::rustv::rv__Node as Node;
    let mut stack = vec![(&value, 0)];
    let mut items = MAX_ITEMS;
    let mut bytes = MAX_TEXT;
    let size = "JSON exceeds the playground text limit";
    let count = "too many JSON elements for the playground";
    while let Some((item, depth)) = stack.pop() {
        match &item.p_node {
            Node::v_String(s) => bytes = bytes.checked_sub(s.len()).ok_or(size)?,
            Node::v_Array(array) => {
                if depth >= 127 {
                    return Err("JSON nesting limit exceeded".into());
                }
                let entries = array.as_slice();
                items = items.checked_sub(entries.len()).ok_or(count)?;
                stack.extend(entries.iter().map(|v| (v, depth + 1)));
            }
            Node::v_Object(map) => {
                if depth >= 127 {
                    return Err("JSON nesting limit exceeded".into());
                }
                let fields = map.as_map();
                items = items.checked_sub(fields.len()).ok_or(count)?;
                for (key, v) in fields {
                    bytes = bytes.checked_sub(key.len()).ok_or(size)?;
                    stack.push((v, depth + 1));
                }
            }
            _ => {}
        }
    }
    json_item(Some(value))
}

fn json_item(item: Option<crate::json::Value>) -> Reply {
    match item {
        Some(value) => save(Object::Json(Arc::new(value))),
        None => reply(()),
    }
}

fn data(op: &str, v: &Value) -> Reply {
    use crate::json_scan::rustv as model;
    let a = &v[1];
    let b = &v[2];
    let c = &v[3];
    macro_rules! value {
        () => {
            handle!(a, Json)
        };
    }
    macro_rules! pattern {
        () => {
            handle!(a, Pattern)
        };
    }
    match op {
        "json.decode" => reply(json_input::decode(string(a)?)?),
        "json.from_value" => reply(json_input::tree(value!().as_ref())),
        "json.raw_field" | "json.raw_array" => {
            use crate::json_scan::rustv as scan;
            if string(a)?.len() > MAX_TEXT {
                return Err("raw JSON exceeds the playground text limit".into());
            }
            if op == "json.raw_field" {
                return reply(scan::rv_raw_field(text(a)?, text(b)?)?);
            }
            let elements = scan::rv_raw_array(text(a)?)?;
            if elements.as_slice().len() > MAX_ITEMS {
                return Err("too many raw JSON elements for the playground".into());
            }
            reply(elements.as_slice())
        }
        "json.parse" => checked_json(model::rv_parse(text(a)?)?),
        "json.parse_bytes" => checked_json(model::rv_parse_bytes(bytes(a)?)?),
        "json.get" => json_item(model::rv_get((*value!()).clone(), text(b)?)),
        "json.at" => json_item(model::rv_at((*value!()).clone(), number(b)?)),
        "json.pointer" => json_item(model::rv_pointer((*value!()).clone(), text(b)?)),
        "json.text" => reply(value!().as_str()),
        "json.bool" => reply(value!().as_bool()),
        "json.int" => reply(value!().as_u64().map(|n| n.to_string())),
        "json.is_null" => reply(value!().is_null()),
        "json.keys" => reply(model::rv_keys((*value!()).clone()).map(|keys| keys.into_vec())),
        "json.with_field" => checked_json(model::rv_with_field(
            (*value!()).clone(), text(b)?, (*handle!(c, Json)).clone(),
        )?),
        "json.array" => reply(
            model::rv_array((*value!()).clone())?
                .into_vec().into_iter()
                .map(|v| save_index(Object::Json(Arc::new(v))))
                .collect::<Result<Vec<_>, _>>()?,
        ),
        "regex.compile" => save(Object::Pattern(regex::rv__pattern(text(a)?, 2 << 20)?)),
        "regex.is_match" => reply(regex::rv_is_match(pattern!(), text(b)?)),
        "regex.find" => reply(regex::rv_find(pattern!(), text(b)?)),
        "regex.find_all" => {
            let matches = regex::rv__collect(pattern!(), text(b)?, MAX_ITEMS as u64 + 1);
            if matches.len() > MAX_ITEMS {
                return Err("too many regex matches for the playground".into());
            }
            reply(matches.into_vec().into_iter()
                .map(|m| (m.p_text, m.p_start, m.p_end))
                .collect::<Vec<_>>())
        }
        "regex.captures" => reply(
            regex::rv_captures(pattern!(), text(b)?).map(|groups| groups.into_vec())
        ),
        "regex.replace" => reply(regex::rv__replace_text(
            pattern!(),
            text(b)?,
            text(c)?,
            number(&v[4])?,
            flag(&v[5])?,
            MAX_TEXT as u64,
        )
        .ok_or("regex output exceeds the playground limit")?),
        _ => Err("unknown SDK call".into()),
    }
}

fn save_named(items: RvList<color::Named>) -> Reply {
    let mut names = Vec::with_capacity(items.len());
    for item in items.elements() {
        let id = save_index(Object::Color(item.p_value))?;
        names.push((item.p_name, id));
    }
    reply(names)
}

fn optional_color(input: &Value) -> Result<Option<color::Value>, String> {
    if input.is_null() {
        return Ok(None);
    }
    Ok(Some(handle!(input, Color)))
}

async fn colors(op: &str, v: &Value) -> Reply {
    let a = &v[1];
    let b = &v[2];
    let c = &v[3];
    let save_color = |value| save(Object::Color(value));
    match op {
        "color.parse" => return save_color(color::rv_parse(text(a)?).await?),
        "color.rgb" => return save_color(color::rv_rgb(number(a)?, number(b)?, number(c)?).await),
        "color.gray" => return save_color(color::rv_gray(real(a)?).await),
        "color.from_rgb" => return save_color(color::rv_from_rgb(number(a)?).await),
        "color.from_rgba" => return save_color(color::rv_from_rgba(number(a)?).await),
        "color.make" => {
            return save_color(
                color::rv_make(text(a)?, real(b)?, real(c)?, real(&v[4])?, real(&v[5])?).await?,
            )
        }
        "color.named" => return save_named(color::rv_named().await),
        "color.gradient" => {
            let colors = a.as_array().ok_or("expected color stops")?;
            if colors.len() > MAX_HANDLES {
                return Err("too many gradient stops".into());
            }
            let mut stops = Vec::with_capacity(colors.len());
            for item in colors {
                stops.push(handle!(item, Color));
            }
            return save(Object::Gradient(
                color::rv_gradient(RvList::new(stops), text(b)?).await?,
            ));
        }
        "color.sample" => {
            return save_color(color::rv_sample(handle!(a, Gradient), real(b)?).await?)
        }
        "color.paint" => {
            return reply(
                color::rv_paint(
                    text(a)?,
                    optional_color(b)?,
                    optional_color(c)?,
                    text(&v[4])?,
                    flag(&v[5])?,
                    flag(&v[6])?,
                    flag(&v[7])?
                )
                .await?
            )
        }
        _ => {}
    }
    let value = handle!(a, Color);
    match op {
        "color.packed" => reply(color::rv_packed(value).await),
        "color.packed_rgba" => reply(color::rv_packed_rgba(value).await),
        "color.components" => {
            let p = color::rv_components(value, text(b)?).await?;
            reply((p.p_first, p.p_second, p.p_third, p.p_alpha))
        }
        "color.hex" => reply(color::rv_hex(value).await),
        "color.format" => reply(color::rv_format(value, text(b)?, flag(c)?).await?),
        "color.luminance" => reply(color::rv_luminance(value).await),
        "color.brightness" => reply(color::rv_brightness(value).await),
        "color.contrast" => reply(color::rv_contrast(value, handle!(b, Color)).await),
        "color.distance" => reply(
            color::rv_distance(value, handle!(b, Color), text(c)?).await?
        ),
        "color.text_color" => save_color(color::rv_text_color(value).await),
        "color.complement" => save_color(color::rv_complement(value).await),
        "color.grayscale" => save_color(color::rv_grayscale(value).await),
        "color.composite" => save_color(color::rv_composite(value, handle!(b, Color)).await),
        "color.rotate" => save_color(color::rv_rotate(value, real(b)?).await),
        "color.lighten" => save_color(color::rv_lighten(value, real(b)?).await),
        "color.darken" => save_color(color::rv_darken(value, real(b)?).await),
        "color.saturate" => save_color(color::rv_saturate(value, real(b)?).await),
        "color.desaturate" => save_color(color::rv_desaturate(value, real(b)?).await),
        "color.simulate" => save_color(color::rv_simulate(value, text(b)?).await?),
        "color.nearest" => save_named(color::rv_nearest(value, number(b)?).await),
        "color.mix" => {
            save_color(color::rv_mix(value, handle!(b, Color), real(c)?, text(&v[4])?).await?)
        }
        "color.ansi_index" => reply(color::rv_ansi_index(value).await),
        "color.ansi" => reply(color::rv_ansi(value, flag(b)?).await),
        "color.equal" => reply(value == handle!(b, Color)),
        _ => Err("unsupported color function".into()),
    }
}
