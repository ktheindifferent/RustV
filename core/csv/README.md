# csv

Read, write and index CSV records. Import with `use std csv;`.

[API guide](../../docs/api/csv.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Decode named columns | `csv.columns`, `csv.decode`, `csv.encode` |
| Use a different delimiter | `csv.decode_with`, `csv.encode_with` |
| Stream typed records | `csv.read_record`, `csv.write_record` |
| Quote a row of text | `csv.row`, `csv.parse` |
| Round-trip tab-separated bytes | `csv.dialect`, `csv.encode_rows`, `csv.decode_rows` |
| Align a table for display | `csv.align_tabs` |
| Iterate over a text file | `csv.open`, `csv.open_flexible`, `csv.next` |
| Write a file in batches | `csv.writer`, `csv.write`, `csv.write_many` |
| Read a header and process batches | `csv.reader`, `csv.headers`, `csv.read` |
| Fetch rows by index | `csv.index_memory`, `csv.index_count`, `csv.lookup` |

## Source files

[`csv.rv`](csv.rv) [`csv_columns.rv`](csv_columns.rv) [`csv_cursor.rv`](csv_cursor.rv) [`csv_file.rv`](csv_file.rv) [`csv_float.rv`](csv_float.rv) [View all sources](.)

## Tests

[`stdlib.csv`](../../tests/contracts/stdlib/csv.rv) · [`stdlib.csv_records`](../../tests/contracts/stdlib/csv_records.rv) · [`stdlib.structured_text`](../../tests/contracts/stdlib/structured_text.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.csv stdlib.csv_records stdlib.structured_text --stage 2
```
