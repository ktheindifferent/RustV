# Function contracts

Run `python3 tools/contracts.py --list` for the inventory or `make test-lab`
to search by function. Each suite uses the runner's seed and replay
conventions. See [the contract guide](../../docs/contract-tests.md)
for examples, property trials and interpretation of incomplete coverage.

| Group | What it checks |
| --- | --- |
| [Compiler](compiler/README.md) | Named passes and their decision paths |
| [Language](language/README.md) | Executable language semantics |
| [Standard library](stdlib/README.md) | Public calls and shared library helpers |
| [Kernel](kernel/README.md) | Native, device, media and SDL routines |
| [Lantern](lantern/README.md) | Game state and engine calculations |

The [runner tests](../contract_runner.py) exercise attribution, snapshots
and coverage. Keep the [reviewed checks](../../tools/test_lab/checks.tsv)
aligned with the specific assertions they describe.
