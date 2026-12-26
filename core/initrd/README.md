# initrd

Pack files for a kernel. Import with `use std initrd;`.

[API guide](../../docs/api/initrd.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Open a boot archive | `initrd.file`, `initrd.directory`, `initrd.build` |

## Source files

[`initrd.rv`](initrd.rv) [`cpio.rv`](cpio.rv)

The [SDK adapter](../../stdlib/modules/initrd.rs) links the implementation to the native runtime.

## Tests

[`stdlib.initrd`](../../tests/contracts/stdlib/initrd.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.initrd --stage 2
```
