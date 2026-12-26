# sqlite_store

Commit a batch of SQLite changes. Import with `use sdk sqlite_store;`.

[API guide](../../../docs/api/sqlite_store.md) · [module index](../../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Create and update a counter | `sqlite_store.change`, `sqlite_store.create`, `sqlite_store.apply` |

Check [Cargo.toml](Cargo.toml) for the package boundary and [lib.rs](lib.rs) for the implementation. See the [SDK package index](../README.md) for the other bundled packages.

Check the package examples from the repository root with `python3 tests/sdk/docs_api.py --check` after building the native SDK.
