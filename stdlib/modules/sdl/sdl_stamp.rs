// SPDX-License-Identifier: GPL-3.0-only
//! Bridge the standard image and Lantern frame layouts to the same
//! validated RustV-SDL nearest-neighbor copy.
use super::policy::{
    self as port,
    native::{Buffer, View},
};
use super::{
    mesh::{self, Tile},
    Rect,
};

pub(super) fn rects(plan: port::rv_StampPlan) -> [[usize; 4]; 2] {
    [plan.p_crop, plan.p_visible].map(|r| {
        [
            r.p_x as usize,
            r.p_y as usize,
            r.p_w as usize,
            r.p_h as usize,
        ]
    })
}

/// A checked crop, visible rectangle and fixed-point sampling phase.
/// Hosts can move two tightly packed tiles without serializing the
/// entire atlas and canvas on every call.
pub struct Region(port::rv_StampPlan);

impl Region {
    pub fn new(
        source: (usize, usize),
        target: (usize, usize),
        crop: Rect,
        to: Rect,
        tint: u64,
        mode: &str,
    ) -> Result<Option<Self>, String> {
        let p = port::rv__stamp(
            source.0 as u64,
            source.1 as u64,
            target.0 as u64,
            target.1 as u64,
            crop,
            to,
            tint,
            View::Read(mode.as_bytes()),
        )?;
        Ok((p.p_visible.p_w > 0).then_some(Self(p)))
    }

    pub fn rects(&self) -> [[usize; 4]; 2] {
        rects(self.0)
    }

    pub fn paint(&self, src: &[u8], dst: &mut [u8]) -> Result<(), String> {
        port::rv__paint_stamp(self.0, View::Read(src), Buffer::new(dst))
    }
}

// LanternEngine stores ARGB words. Only gather the requested part of
// the sprite sheet and the visible part of the frame.
pub fn argb(
    (sprite, sw, sh): (&[u32], usize, usize),
    (canvas, w, h): (&[u32], usize, usize),
    crop: Rect,
    to: Rect,
    tint: u64,
    mode: &str,
) -> Result<Option<Tile>, String> {
    let Some(region) = Region::new((sw, sh), (w, h), crop, to, tint, mode)? else {
        return Ok(None);
    };
    if sw * sh != sprite.len() || w * h != canvas.len() {
        return Err("invalid SDL sprite surface".into());
    }
    let source = mesh::read_rect(sprite, sw, region.0.p_crop);
    let mut tile = mesh::read_rect(canvas, w, region.0.p_visible);
    region.paint(&source, &mut tile)?;
    Ok(Some(Tile::from_rgba(region.0.p_visible, &tile)))
}
