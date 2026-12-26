# Standard library contracts

Look up the import in [the API index](../../../docs/api/README.md)
and find its suite with `python3 tools/contracts.py --list`. A large
module can have several suites for distinct protocols or input types.

For example, `python3 tools/contracts.py stdlib.webapp --stage 2` runs
the [web application contracts](webapp.rv). The [contract guide](../../../docs/contract-tests.md)
explains how to capture a failing input and inspect direct references,
runtime hits and safety assertions.
