# Gitbox

[main.rv](main.rv) and [cli.rv](cli.rv) are starting points for the
command-line application. The `mcp_*.rv` files handle the Gitbox MCP
commands and responses. This application has its own protocol and
[tests](../../tests/gitbox/mcp/README.md). For RustV project settings
see [the compiler's project tools](../../tools/project/README.md).

| Area | Entry point |
| --- | --- |
| Desktop application | [GTK client](gui/README.md) |
| Repository and export storage | [Storage](storage/README.md) |
| Existing Rust callers | [Compatibility library](compat/README.md) |
| Usage | [Example programs](examples/README.md) |

Use [the integration tests](../../tests/gitbox/README.md) when changing
a command, file format or output field.
