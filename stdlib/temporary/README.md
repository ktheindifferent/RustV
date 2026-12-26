# Temporary handles

[lib.rs](lib.rs) connects RustV file policy to native handles.
[Anonymous files](anonymous.rs) and [named entries](named.rs) have
different lifetimes. Exercise both with [tests.rs](tests.rs).
See [the filesystem API](../../docs/api/fs.md) for RustV callers.
