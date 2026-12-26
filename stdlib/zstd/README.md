# Zstandard stream adapter

[lib.rs](lib.rs) bridges Parquet pages and stream calls to the
[RustV compression sources](../../core/compression/README.md).
Its interface covers the operations needed by the SDK. For format
and output limit checks see [the compression contracts](../../docs/contract-tests.md#check-compression-kernels).
