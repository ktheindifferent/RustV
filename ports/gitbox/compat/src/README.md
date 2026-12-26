# Gitbox compatibility implementation

[lib.rs](lib.rs) exports the interface used by existing Rust consumers.
[main.rs](main.rs) supplies the command-line entry. [Archive handling](archive.rs),
[research exports](research.rs) and [Parquet output](parquet_export.rs)
connect callers to the port and SDK. See [the compatibility checks](../tests/README.md)
before changing public types.
