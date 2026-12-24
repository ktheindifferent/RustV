// SPDX-License-Identifier: GPL-3.0-only
//! Shared by native raster, the playground and compiled Lantern Web.
use super::{policy, Arc, Image};

pub(crate) fn decode(data: &[u8]) -> Result<Image, String> {
    policy::rv__bmp_decode(policy::native::View::Read(data))
}

pub(crate) fn encode(image: Image) -> Result<Arc<[u8]>, String> {
    policy::rv__bmp_encode(image)
}
