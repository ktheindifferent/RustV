# tween

Animate a value or sample a curve. Import with `use std tween;`.

[API guide](../../docs/api/tween.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Change the range of a measurement | `tween.progress`, `tween.lerp`, `tween.remap` |
| Loop, reverse and ease a motion | `tween.repeat`, `tween.ping_pong`, `tween.smooth` |
| Choreograph a jump | `tween.keyframes`, `tween.cubic`, `tween.back_out` |
| Follow a moving target | `tween.approach`, `tween.follow`, `tween.angle` |

## Source files

[`tween.rv`](tween.rv)

The [SDK adapter](../../stdlib/modules/tween.rs) links the implementation to the native runtime.

## Tests

[`stdlib.tween`](../../tests/contracts/stdlib/tween.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.tween --stage 2
```
