# Compiler integration tests

These drivers invoke the compiler on programs and temporary projects,
then check diagnostics, output, generated sources and editor operations.
[Projects](projects.py), [workspaces](workspaces.py) and
[the language server](lsp.py) cover the development workflow.
[Generated sources](generated_sources.py) checks Make dependencies.
For individual compiler passes see [the compiler contracts](../contracts/compiler/README.md).
