# Gitbox storage

[lib.rs](lib.rs) is the host entry point referenced by the
[SDK manifest](../../../stdlib/packages/gitbox_storage/Cargo.toml).
[Checkouts](checkouts.rv), [binary data](binary.rv) and
[research](research.rv) use RustV helpers alongside the host's
database, metadata and file adapters. See [the port tests](../../../tests/gitbox/README.md)
for stored format and migration checks.
