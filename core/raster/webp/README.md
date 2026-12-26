# WebP images

[The WebP container](raster_webp.rv) leads to [VP8](raster_vp8.rv)
or [the lossless decoder](raster_webp_lossless.rv). The lossless path
uses [prefix codes](raster_webp_prefix.rv) and
[pixel transforms](raster_webp_transform.rv). See
[the writer](raster_webp_write.rv) for encoding and
[the raster API](../../../docs/api/raster.md) for input limits.
