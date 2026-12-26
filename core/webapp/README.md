# webapp

Route requests and decode form data. Import with `use std webapp;`.

[API guide](../../docs/api/webapp.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Match a path and build a link | `webapp.router`, `webapp.segments`, `webapp.dispatch` |
| Keep repeated query values | `webapp.query`, `webapp.values`, `webapp.single` |
| Choose a representation | `webapp.content_type`, `webapp.negotiate`, `webapp.byte_range` |

## Source files

[`webapp.rv`](webapp.rv)

The [SDK adapter](../../stdlib/modules/webapp.rs) links the implementation to the native runtime.

## Tests

[`stdlib.webapp`](../../tests/contracts/stdlib/webapp.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.webapp --stage 2
```
