# Language server

[features.rs](features.rs) handles editor operations. [index.rs](index.rs)
and [catalog.rs](catalog.rs) supply project and SDK lookups. The
[generated catalog](catalog.api) also provides names to Test Lab.

After changing public declarations, run `python3 tools/standard_signatures.py`
and `python3 tests/compiler/lsp.py --catalog` from the repository root.
See [the editor extension](../../.vscode/extensions/rustv/README.md)
for the client side.
