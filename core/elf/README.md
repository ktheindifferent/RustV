# elf

Read and build ELF files. Import with `use std elf;`.

[API guide](../../docs/api/elf.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Describe an object file | `elf.relocatable64`, `elf.parse`, `elf.header` |
| Plan a static image | `elf.executable64`, `elf.segments`, `elf.plan` |
| Inspect a static library | `elf.archive` |

## Source files

[`elf.rv`](elf.rv)

The [SDK adapter](../../stdlib/modules/elf.rs) links the implementation to the native runtime.

## Tests

[`stdlib.elf`](../../tests/contracts/stdlib/elf.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.elf --stage 2
```
