# Compiler contracts

These suites exercise [individual compiler passes](../../../compiler/README.md).
Start with [argument bounds](bounds.rv), [callback analysis](callbacks.rv)
or [catalog handling](catalog.rv). Test both accepted and rejected forms
and compare the recorded diagnostic with the relevant input location.

Run `python3 tools/contracts.py compiler --stage 2` after building stage 2.
Use [the coverage guide](../../../docs/contract-tests.md) for decisions
reached only by fixed examples.
