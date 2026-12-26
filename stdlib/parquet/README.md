# Parquet host support

[lib.rs](lib.rs) connects the [RustV Parquet module](../../core/parquet/README.md)
to [storage](storage.rs), [the writer](writer.rs) and the [browser](browser.rs).
Page compression uses the [Snappy](../snap/README.md) and
[Zstandard](../zstd/README.md) adapters. Consult the
[Parquet API](../../docs/api/parquet.md) for supported data shapes.
