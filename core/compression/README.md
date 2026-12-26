# Shared compression and archive code

[Checksums](checksum.rv), [DEFLATE output](deflate.rv) and [inflate](inflate.rv)
support [gzip](../../docs/api/gzip.md) and [ZIP](../../docs/api/zip_writer.md).
[ZIP layout](zip_layout.rv) validates stored offsets and lengths before
the reader or writer uses them. [The archive adapter](library_archive.rv)
shares this logic with SDK packaging.

[Snappy](snappy.rv) and the [Zstandard reader](zstd_read.rv) and
[writer](zstd_write.rv) also handle Parquet pages. Check framing,
truncation and output budgets with the
[compression contracts](../../docs/contract-tests.md#check-compression-kernels).
