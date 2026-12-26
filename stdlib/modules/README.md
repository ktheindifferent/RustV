# Standard module adapters

[lib.rs](lib.rs) connects compiler-visible modules to the native SDK.
Start in [core](../../core/README.md) for the RustV source underlying a
call. This directory contains the remaining host implementations,
type bridges and bindings to generated code.

| Boundary | Files |
| --- | --- |
| Buffers and encoded data | [Bytes](bytes/README.md), [text](text/README.md), [regular expressions](regex/README.md), [CSV](csv/README.md), [JSON](json/README.md) |
| Processes and machines | [Environment](env/README.md), [platform](platform/README.md), [tasks](task/README.md), [files](fs/README.md), [I/O](io/README.md) |
| Network and repositories | [Sockets](net/README.md), [HTTP](http/README.md), [Git](git/README.md) |
| Numeric and media | [Statistics](stats/README.md), [random sources](random/README.md), [hashes](hash/README.md), [SDL](sdl/README.md) |
| Cross-target support | [Shared types](types/README.md) and [portable tests](tests/README.md) |

Check public declarations with `python3 tools/standard_signatures.py`.
The [API index](../../docs/api/README.md) shows the supported entry points.
