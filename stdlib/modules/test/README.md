# Assertions, test fixtures and commands

[adapter.rv](adapter.rv) connects [std test](../../../docs/api/test.md) to
the full and standalone SDKs. It reports scalar assertion failures, reads
fixtures on an I/O worker and records named events, time advances and the
selected branch of a channel operation. Keep payloads out of trace rows.
When a trial callback unwinds, the adapter prints the current input for
`--replay`. The normal error path stays in RustV.

The command worker starts a program with its argument vector, writes stdin
and drains each output pipe separately. A failed launch, timeout, excess
output or invalid UTF-8 is an error. A normal exit delivers its status,
including nonzero codes. The worker owns the direct child and waits for it
after a kill. See the [command example](../../../docs/api/test.md#run-an-application).

The [core test library](../../../core/test/README.md) defines assertion,
fixture and trace rules. The [task runtime](../task/README.md) owns the
clock. Run `make check-test-suite`, `make check-standalone-sdk` and
`build/standalone-sdk/rustv run tests/programs/runtime/runner_support.rv tests/programs/runtime/clock_driver.rv -- . build/standalone-sdk/rustv`
from the repository root to check event ordering and replay failures.
