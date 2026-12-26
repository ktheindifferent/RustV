# vision

Prepare images and locate objects. Import with `use std vision;`.

[API guide](../../docs/api/vision.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Prepare a model input | `vision.plan`, `vision.prepare`, `vision.normalize` |
| Restore a mask | `vision.resize`, `vision.plane`, `vision.restore` |
| Preserve transparent edges | `vision.premultiply`, `vision.straight_rgba` |
| Process an image in tiles | `vision.tiled` |
| Select detections | `vision.project`, `vision.unproject`, `vision.iou` |

## Source files

[`vision.rv`](vision.rv)

The [SDK adapter](../../stdlib/modules/vision.rs) links the implementation to the native runtime.

## Tests

[`stdlib.vision`](../../tests/contracts/stdlib/vision.rv) · [`stdlib.vision_inputs`](../../tests/contracts/stdlib/vision_inputs.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.vision stdlib.vision_inputs --stage 2
```
