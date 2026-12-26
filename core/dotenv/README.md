# dotenv

Read and edit project settings. Import with `use std dotenv;`.

[API guide](../../docs/api/dotenv.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Read literal settings | `dotenv.valid_name`, `dotenv.parse`, `dotenv.names` |
| Manage a template | `dotenv.quote`, `dotenv.set_value`, `dotenv.remove` |
| Resolve a setting in an application | `dotenv.load`, `dotenv.lookup` |

## Source files

[`dotenv.rv`](dotenv.rv)

## Tests

[`stdlib.dotenv`](../../tests/contracts/stdlib/dotenv.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.dotenv --stage 2
```
