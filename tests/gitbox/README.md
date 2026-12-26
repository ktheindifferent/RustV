# Gitbox integration

The [port](../../ports/gitbox/README.md) has independent checks for
[command-line behavior](gitbox_cli.py), [repository discovery](gitbox_discovery.py),
[binary data](gitbox_binary.py) and [the desktop client](gitbox_desktop.py).
See [MCP tests](mcp/README.md) for server behavior. These fixtures should
use temporary repositories and synthetic data.
