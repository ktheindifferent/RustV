# pe

Inspect PE files and build EFI applications. Import with `use std pe;`.

[API guide](../../docs/api/pe.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Emit a relocatable application | `pe.efi_x64`, `pe.parse`, `pe.header` |

## Source files

[`pe.rv`](pe.rv)

The [SDK adapter](../../stdlib/modules/pe.rs) links the implementation to the native runtime.

## Tests

[`stdlib.pe`](../../tests/contracts/stdlib/pe.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.pe --stage 2
```
