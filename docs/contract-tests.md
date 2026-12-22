# Run the RustV contract tests

Use a source checkout with the [compiler build prerequisites](toolchain.md#bootstrap).
Run these commands at the repository root. The runner uses the native SDK
beside the selected compiler. Rebuild after changing a standard library body.

```sh
make compiler build/rustv2
python3 tools/contracts.py --list
python3 tools/contracts.py --strict
python3 tools/contracts.py compiler language --stage 2
python3 tools/contracts.py stdlib.bytes stdlib.encoding --seed 781273 --cases 1024
```

Each suite lives under `tests/contracts` and uses the
[shared test helpers](../tests/contracts/support.rv). The native
test runner starts every `test_` function in a fresh process. The suite
runs in a temporary directory under `build/contracts`. A compile error,
failed assertion, panic, timeout or missing case fails the command.
Use `--timeout 300` for a five-minute budget per compile-and-test batch.

Each standard library module has its own suite. For example, the
[graph tests](../tests/contracts/stdlib/graph.rv) compare paths against
distances computed independently on five nodes. The
[stream tests](../tests/contracts/stdlib/streams.rv) supply readers that
return one byte at a time or exceed the requested size. File tests use
temporary directories. Generated inputs are reproducible. OS-provided
values and worker completion order can vary, so the corresponding tests
check the allowed range of results.

## Repeat a failure

Each property checks 22 fixed inputs, including zero, power-of-two
boundaries and the largest unsigned integer, then 64 generated inputs
by default. Choose 1 through 100,000 with `--cases`. Trial *i* receives
`random.int_at(seed, i)` and the default seed is 42. Input values use
the full unsigned 64-bit range. Data generators keep allocations small
even when testing large declared sizes and offsets.

Copy the replay command printed on failure. For example, this exercises
the largest callback input index in the compiler's type checker.

```sh
python3 tools/contracts.py compiler.inference --replay 18446744073709551615
```

Replay supplies that input to every property in the selected suite.
Fixed assertions outside properties still run. You can also use
`build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/bytes.rv`
to run a module directly. Add `compiler/*.rv` when testing compiler code.

## Read the evidence

- `--list --json` reports cases, source files, explicit function calls and missing names. The standard library denominator comes from the [migration inventory](../tools/stdlib_progress.py). It counts public `std` functions with RustV bodies, including those using host operations. Constructors, prelude built-ins, private helpers, engine bindings and SDK packages are outside that count.
- Compiler suites link the current `compiler/*.rv` sources into the test program. The runner reads native LCOV data and reports executed compiler lines, branch outcomes and functions with no line hit. A direct call in a test file is a source reference. It does not measure the paths inside an installed library.
- `--strict` checks the full inventory and fails on missing direct calls or compiler functions with no line hit. Use `--list --strict` for a source-only check. With `--json`, seeds and replay inputs are decimal strings to preserve all 64 bits.
- Also run the [stage comparisons](toolchain.md#bootstrap) and the [randomized frontend checks](../tests/compiler_fuzz.py) with `python3 tests/compiler_fuzz.py --native --seed 0 --cases 5500`. Review contracts when a port changes. Passing tests cover the inputs exercised by the suite.
