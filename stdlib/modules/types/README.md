# Shared record types

The `*_types.rs` files hold host representations used by more than one
target. [The synchronous compiler](../../../bootstrap/synchronous.rs)
includes selected files directly. Keep field types and order consistent
with the [RustV declarations](../../../core/README.md).
Run `python3 tools/standard_signatures.py` and
`python3 tests/stages/module_targets.py` after a type change.
