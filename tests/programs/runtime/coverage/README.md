# Coverage inputs

[The coverage driver](../coverage_driver.rv) embeds these RustV programs
and writes them into temporary projects. Line numbers are part of the
expected reports. Update the corresponding checks when moving a statement.

- [Package](package.rv) and [branches](branch.rv) exercise project selection and missed lines.
- [Jobs](jobs.rv) covers concurrent calls to a callback.
- [Counter updates](increment.rv) checks the two paths of a conditional update.
- [Propagation](propagate.rv) puts several branch decisions on one line.
- [Cleanup](cleanup.rv) checks deferred work on different exits.

Run `make check-test-coverage` from the repository root. These inputs
use the repository's [GPL-3.0-only license](../../../../LICENSE).
