# datagrid

Browse a virtual table. Import with `use std datagrid;`.

[API guide](../../docs/api/datagrid.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Format visible rows | `datagrid.create`, `datagrid.columns`, `datagrid.headers` |
| Move a selection | `datagrid.select`, `datagrid.selected`, `datagrid.includes` |
| Drag and scroll | `datagrid.step`, `datagrid.hit`, `datagrid.bounds` |
| Apply an ordering | `datagrid.sort`, `datagrid.sorting`, `datagrid.order` |

## Source files

[`datagrid.rv`](datagrid.rv)

The [SDK adapter](../../stdlib/modules/datagrid.rs) links the implementation to the native runtime.

## Tests

[`stdlib.datagrid`](../../tests/contracts/stdlib/datagrid.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.datagrid --stage 2
```
