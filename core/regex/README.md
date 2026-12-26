# regex

Find and replace patterns. Import with `use std regex;`.

[API guide](../../docs/api/regex.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Capture a field and its position | `regex.compile`, `regex.is_match`, `regex.find` |
| Replace literal text | `regex.escape` |
| Use captures in a replacement | `regex.replace` |
| Test a binary record for a marker | `regex.compile_bytes`, `regex.matches_bytes`, `regex.replace_bytes` |
| Rewrite byte records | `regex.replace_records` |

## Source files

[`regex.rv`](regex.rv) [`regex_api.rv`](regex_api.rv) [`regex_assert.rv`](regex_assert.rv) [`regex_class.rv`](regex_class.rv) [`regex_escape.rv`](regex_escape.rv) [View all sources](.)

## Tests

[`stdlib.regex`](../../tests/contracts/stdlib/regex.rv) · [`stdlib.regex_budget`](../../tests/contracts/stdlib/regex_budget.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.regex stdlib.regex_budget --stage 2
```
