// SPDX-License-Identifier: GPL-3.0-only
//! Pass worker sprites and native Lantern palettes through the same RustV decoder.
use super::policy::{
    self,
    native::{Buffer, View},
};
use super::{IndexSpec, RvList};

/// Expand straight into a worker sprite without allocating an image handle.
pub fn rgba(
    data: &[u8],
    width: u64,
    height: u64,
    spec: &IndexSpec,
    colors: &[u8],
) -> Result<Vec<u8>, String> {
    let src = View::Read(data);
    let palette = View::Read(colors);
    let bitmap = policy::rv__expansion(src, width, height, spec.clone(), palette)?;
    let mut rgba = vec![0; (width * height * 4) as usize];
    policy::rv__expand_into(src, width, height, bitmap, palette, Buffer::new(&mut rgba))?;
    Ok(rgba)
}

/// Native Lantern sprites store each pixel as an ARGB word.
pub fn argb(
    data: &[u8],
    width: u64,
    height: u64,
    spec: &IndexSpec,
    palette: RvList<u64>,
) -> Result<Vec<u32>, String> {
    let colors = policy::rv__palette(policy::RvList::from_shared(palette.into_shared()))?;
    let pixels = rgba(data, width, height, spec, &colors)?;
    Ok(pixels
        .chunks_exact(4)
        .map(|p| u32::from_be_bytes([p[3], p[0], p[1], p[2]]))
        .collect())
}
