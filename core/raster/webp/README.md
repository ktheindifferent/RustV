# WebP images

[The WebP container](raster_webp.rv) leads to [VP8](raster_vp8.rv)
or [the lossless decoder](raster_webp_lossless.rv). The lossless path
uses [prefix codes](raster_webp_prefix.rv) and
[pixel transforms](raster_webp_transform.rv). See
[the writer](raster_webp_write.rv) for encoding and
[the raster API](../../../docs/api/raster.md) for input limits.

The [shared workspace](../raster_photo_blocks.rv) accounts for the
transform and entropy maps before decoding. The main VP8L image may
need more table groups. See the [caller memory guide](../../../docs/api/native.md#decode-jpeg-and-webp-in-caller-memory)
for the retry rule and [kernel tests](../../../tests/contracts/kernel/photo.rv)
for the three-group example.
