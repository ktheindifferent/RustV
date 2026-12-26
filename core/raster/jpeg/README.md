# JPEG processing

Start with [the codec](raster_jpeg.rv) and [image layout](raster_jpeg_layout.rv).
[Predictive scans](raster_jpeg_lossless.rv) implement the seven predictors
in [ITU-T T.81 Annex H](https://www.w3.org/Graphics/JPEG/itu-t81.pdf#page=136).
For eight-bit sequential and progressive JPEG,
[scan processing](raster_jpeg_scan.rv), [DCT routines](raster_jpeg_dct.rv)
and [pixel conversion](raster_jpeg_pixels.rv) keep encoded data and
output color handling separate. See [the raster API](../../../docs/api/raster.md)
and [format contracts](../../../docs/contract-tests.md#check-image-formats).
