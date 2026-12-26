# TIFF processing

[Layout](raster_tiff_layout.rv) handles image organization.
[The codec](raster_tiff.rv) reads TIFF input and
[the writer](raster_tiff_write.rv) emits output. Compare dimensions,
offsets and decoded pixels with the
[image contracts](../../../docs/contract-tests.md#check-image-formats).
See [the raster API](../../../docs/api/raster.md) for supported layouts.
