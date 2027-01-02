# JPEG processing

Start with [the codec](raster_jpeg.rv) and [image layout](raster_jpeg_layout.rv).
[Predictive scans](raster_jpeg_lossless.rv) implement the seven predictors
in [ITU-T T.81 Annex H](https://www.w3.org/Graphics/JPEG/itu-t81.pdf#page=136).
For eight-bit sequential and progressive JPEG,
[scan processing](raster_jpeg_scan.rv), [DCT routines](raster_jpeg_dct.rv)
and [pixel conversion](raster_jpeg_pixels.rv) keep encoded data and
output color handling separate. See [the raster API](../../../docs/api/raster.md)
and [format contracts](../../../docs/contract-tests.md#check-image-formats).

## Integer transforms

The [encoder](raster_jpeg_write.rv) converts an eight-by-eight block to Y,
Cb and Cr together. Paired samples have equal weights at even frequencies
and opposite weights at odd frequencies. The odd part of the cosine matrix
is symmetric, so the encoder and [decoder](raster_jpeg_dct.rv) share it.
Each pass uses a basis scaled by 2^14. Transposing the first pass gives
the second pass contiguous rows. Round after both passes.

For regression checks run `python3 tools/contracts.py stdlib.raster_jpeg stdlib.raster_dwa stdlib.raster_exr`.
The JPEG contracts pin coded bytes and decoded pixels. The OpenEXR DWA
reader also uses the zigzag order.
