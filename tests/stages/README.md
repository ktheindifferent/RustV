# Compiler stage checks

These drivers compare diagnostics, generated code and executable
behavior at the selected compiler stages. [Module targets](module_targets.py)
checks the synchronous inventory. [API differences](api_diff.py)
exercises compatibility reports. Input programs are organized by
[topic](../programs/README.md).

See [database fixtures](database/README.md) and
[project tools](project/README.md) for specialized checks.
Use [the Make recipes](../../mk/check/README.md) for stage arguments
and dependencies.
