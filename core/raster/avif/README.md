# AVIF image input

[raster_avif_boxes.rv](raster_avif_boxes.rv) handles the container.
[raster_avif.rv](raster_avif.rv) coordinates decoding. The `raster_av1_*`
files separate bitstream, header, tile, coefficient and transform logic.
Consult the [raster guide](../../../docs/api/raster.md) for the supported
image profiles and the [format tests](../../../docs/contract-tests.md#check-image-formats)
for boundary checks.
