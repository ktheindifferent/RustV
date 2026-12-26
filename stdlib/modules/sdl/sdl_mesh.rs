// SPDX-License-Identifier: GPL-3.0-only
//! Transfer checked vertex and pixel data to core/sdl/mesh.rv. The native and
//! WebAssembly hosts use the same topology, coverage and compositing rules.
use super::policy::{
    self as port,
    native::{Buffer, View},
};
use super::{RvList, Vertex};

fn plan(v: &[u8], i: &[u8], w: usize, h: usize) -> Result<port::rv_MeshPlan, String> {
    port::rv__mesh_plan(View::Read(v), View::Read(i), w as u64, h as u64)
}

fn paint(
    v: &[u8],
    i: &[u8],
    (input, sw, sh): (&[u8], usize, usize),
    (output, w, h): (&mut [u8], usize, usize),
    x: usize,
    y: usize,
) -> Result<(), String> {
    port::rv__mesh_paint(
        View::Read(v),
        View::Read(i),
        View::Read(input),
        port::rv__plane(sw as u64, sh as u64),
        Buffer::new(output),
        port::rv__plane(w as u64, h as u64),
        x as u64,
        y as u64,
    )
}

pub fn rgba(
    v: &[u8],
    i: &[u8],
    source: (&[u8], usize, usize),
    target: (&mut [u8], usize, usize),
) -> Result<usize, String> {
    let layout = plan(v, i, target.1, target.2)?;
    if layout.p_work != 0 {
        paint(v, i, source, target, 0, 0)?;
    }
    Ok(layout.p_work as usize)
}

pub struct Tile {
    pub x: i32,
    pub y: i32,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

fn pixel(word: &u32) -> [u8; 4] {
    word.rotate_left(8).to_be_bytes()
}

// The mesh and sprite copy paths share this conversion. The RustV
// planners have already clipped and validated the rectangle.
pub(super) fn read_rect(canvas: &[u32], pitch: usize, r: port::rv_SdlRect) -> Vec<u8> {
    let (x, y, w, h) = (
        r.p_x as usize,
        r.p_y as usize,
        r.p_w as usize,
        r.p_h as usize,
    );
    let mut tile = Vec::with_capacity(w * h * 4);
    for row in y..y + h {
        let start = row * pitch + x;
        tile.extend(canvas[start..start + w].iter().flat_map(pixel));
    }
    tile
}

impl Tile {
    pub(super) fn from_rgba(r: port::rv_SdlRect, data: &[u8]) -> Self {
        let pixels = data
            .chunks_exact(4)
            .map(|q| u32::from_be_bytes([q[3], q[0], q[1], q[2]]))
            .collect();
        Self {
            x: r.p_x as i32,
            y: r.p_y as i32,
            width: r.p_w as usize,
            height: r.p_h as usize,
            pixels,
        }
    }
}

// LanternEngine stores ARGB words. Work only on the visible part of the
// mesh so a small animated sign doesn't copy the whole game frame.
pub fn argb(
    vertices: RvList<Vertex>,
    indices: RvList<u64>,
    (sprite, sw, sh): (&[u32], usize, usize),
    (canvas, w, h): (&[u32], usize, usize),
) -> Result<Option<Tile>, String> {
    let (v, i) = port::rv__mesh_data(
        port::RvList::from_shared(vertices.into_shared()),
        port::RvList::from_shared(indices.into_shared()),
    )?;
    let layout = plan(&v, &i, w, h)?;
    if layout.p_work == 0 {
        return Ok(None);
    }
    if w.checked_mul(h) != Some(canvas.len()) || sw.checked_mul(sh) != Some(sprite.len()) {
        return Err("invalid mesh surface".into());
    }
    let r = layout.p_bounds;
    let mut tile = read_rect(canvas, w, r);
    let image: Vec<u8> = sprite.iter().flat_map(pixel).collect();
    paint(
        &v,
        &i,
        (&image, sw, sh),
        (&mut tile, r.p_w as usize, r.p_h as usize),
        r.p_x as usize,
        r.p_y as usize,
    )?;
    Ok(Some(Tile::from_rgba(r, &tile)))
}
