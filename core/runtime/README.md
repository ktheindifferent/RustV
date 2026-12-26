# Shared runtime support

[Record values](record_values.rv) preserve the shape and numeric widths
of typed values crossing format boundaries. The SDK also uses helpers
here for tasks, service requests, storage and process I/O.

Use [the library recipes](../../mk/library.mk) to see which callers
compile each file. Keep source basenames unique across the
[standard library](../README.md), including helpers used by several targets.
