# parquet

Read and write typed Parquet files. Import with `use std parquet;`.

[API guide](../../docs/api/parquet.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Save and read one metadata row | `parquet.utf8`, `parquet.write`, `parquet.required_text_row` |
| Inspect and page through a dataset | `parquet.inspect`, `parquet.read_page` |
| Write nested data with an explicit mode | `parquet.int64`, `parquet.boolean`, `parquet.large_utf8` |

## Source files

[`parquet.rv`](parquet.rv) [`parquet_catalog.rv`](parquet_catalog.rv) [`parquet_compact.rv`](parquet_compact.rv) [`parquet_decode.rv`](parquet_decode.rv) [`parquet_footer.rv`](parquet_footer.rv) [View all sources](.)

## Tests

[`stdlib.parquet`](../../tests/contracts/stdlib/parquet.rv) · [`stdlib.parquet_pages`](../../tests/contracts/stdlib/parquet_pages.rv) · [`stdlib.parquet_nested`](../../tests/contracts/stdlib/parquet_nested.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.parquet stdlib.parquet_pages stdlib.parquet_nested --stage 2
```
