# buffer

Assemble and patch byte buffers. Import with `use std buffer;`.

[API guide](../../docs/api/buffer.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Place fields by offset | `buffer.uint`, `buffer.signed`, `buffer.build` |
| Move a record or change its length | `buffer.copy_within`, `buffer.splice` |
| Write sequentially | `buffer.writer`, `buffer.position`, `buffer.append` |

## Source files

[`buffer.rv`](buffer.rv)

The [SDK adapter](../../stdlib/modules/buffer.rs) links the implementation to the native runtime.

## Tests

[`stdlib.buffer`](../../tests/contracts/stdlib/buffer.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.buffer --stage 2
```
