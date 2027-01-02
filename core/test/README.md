# test

Check a RustV program. Import with `use std test;`.

[API guide](../../docs/api/test.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Check a score and a timer | `test.equal`, `test.not_equal`, `test.expect` |
| Check a web route | `test.fails`, `test.contains`, `test.calls` |
| Check every move in a game | `test.steps` |
| Read a fixture | `test.fixture`, `test.snapshot`, `test.snapshot_bytes` |
| Clean up a temporary resource | `test.with_fixture` |
| Check rows of data | `test.each`, `test.table` |
| Generate repeatable inputs | `test.property`, `test.integers` |
| Replay a failing input | `test.trials`, `test.trial_inputs` |
| Reduce a counterexample | `test.check`, `test.shrink_int` |
| Try every index and its neighbors | `test.exhaustive`, `test.fuzz_limit`, `test.boundaries` |
| Exercise a parser with changed inputs | `test.sample_text`, `test.sample_bytes`, `test.fuzz_bytes` |
| Script a dependency | `test.mock`, `test.reply`, `test.verify_mock` |
| Run an application | `test.command`, `test.run` |
| Control a scheduler clock | `test.advance`, `test.event` |

## Source files

[`test.rv`](test.rv) [`test_assertions.rv`](test_assertions.rv) [`test_fixtures.rv`](test_fixtures.rv) [`test_schedule.rv`](test_schedule.rv) [`test_command.rv`](test_command.rv)

The [RustV adapter](../../stdlib/modules/test/adapter.rv) links the implementation to the native runtime.

## Tests

[`stdlib.test`](../../tests/contracts/stdlib/test.rv) · [cross-stage driver](../../tests/programs/runtime/test_driver.rv) · [shared cases](../../tests/programs/runtime/test_suite.rv)

Run from the repository root.

```sh
make check-test-suite
build/rustv1 test tests/programs/runtime/test_suite.rv
build/contracts/test-lab --contracts stdlib.test build/test-library
python3 tools/contracts.py stdlib.test --stage 2
```
