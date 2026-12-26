# clock_metrics

Read Linux clock synchronization. Import with `use sdk clock_metrics;`.

[API guide](../../../docs/api/clock_metrics.md) · [module index](../../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Distinguish a clock fault from a missing reading | `clock_metrics.linux_discipline` |

Check [Cargo.toml](Cargo.toml) for the package boundary and [lib.rs](lib.rs) for the implementation. See the [SDK package index](../README.md) for the other bundled packages.

Check the package examples from the repository root with `python3 tests/sdk/docs_api.py --check` after building the native SDK.

[The RustV interpreter](../../../core/system/clock_state.rv) distinguishes
clock faults, unsynchronized samples and unavailable readings. Test it with
`python3 tools/contracts.py stdlib.clock_state --stage 2`.
