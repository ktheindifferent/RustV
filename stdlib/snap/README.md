# Snappy page adapter

[lib.rs](lib.rs) supplies workspace and output buffers for the
[Snappy codec](../../core/compression/snappy.rv). The
[Parquet adapter](../parquet/README.md) uses the raw page interface.
Check overlap and page boundaries with the
[compression contracts](../../docs/contract-tests.md#check-compression-kernels).
