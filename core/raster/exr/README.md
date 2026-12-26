# OpenEXR decoding

[raster_exr.rv](raster_exr.rv) coordinates block decoding and writes pixels
into the destination buffer. [DWA processing](raster_dwa.rv) uses
[channel groups](raster_dwa_groups.rv) and [block transforms](raster_dwa_dct.rv).
Check the [raster API](../../../docs/api/raster.md) and
[format contracts](../../../docs/contract-tests.md#check-image-formats)
when changing supported channels or compression modes.
