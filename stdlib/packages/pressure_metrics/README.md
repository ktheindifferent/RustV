# pressure_metrics

Read Linux pressure and group limits. Import with `use sdk pressure_metrics;`.

[API guide](../../../docs/api/pressure_metrics.md) · [module index](../../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Choose a measurement scope | `pressure_metrics.current_group`, `pressure_metrics.system` |

Check [Cargo.toml](Cargo.toml) for the package boundary and [lib.rs](lib.rs) for the implementation. See the [SDK package index](../README.md) for the other bundled packages.

[RustV scope selection](../../../core/system/pressure_scope.rv) checks the process and mount tables. [The Linux reader](linux.rs) opens the candidate directories and [the sampler](scope.rs) checks membership before and after reading the counters.

Check the package examples from the repository root with `python3 tests/sdk/docs_api.py --check` after building the native SDK.

[RustV sampling](../../../core/system/pressure_scope.rv) checks process
membership before and after reading a group. Test selection and migration
with `python3 tools/contracts.py stdlib.pressure_scope`.
