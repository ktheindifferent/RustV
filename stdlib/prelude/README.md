# Test instrumentation

[contract_probes.rs](contract_probes.rs) records calls and source
locations in a measured SDK. The [prelude](../prelude.rs) wires these
hooks into the test build. See [contract tests](../../docs/contract-tests.md)
for the meaning of an entry hit, trial and uncovered line.
