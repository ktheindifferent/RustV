# system

Use the clipboard and notifications. Import with `use std system;`.

[API guide](../../docs/api/system.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Copy a result or signal completion | `system.copy_text`, `system.clipboard_text`, `system.notify` |

## Source files

[`system.rv`](system.rv)

The [SDK adapter](../../stdlib/modules/system.rs) links the implementation to the native runtime.

## Tests

[`stdlib.system`](../../tests/contracts/stdlib/system.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.system --stage 2
```
