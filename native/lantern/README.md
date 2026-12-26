# RustV helpers for the native host

Start with [entry.rv](entry.rv), [controls.rv](controls.rv) and
[drawing.rv](drawing.rv). [Panel](panel.rv), [menu](menu.rv),
[gestures](gestures.rv) and [tiles](tiles.rv) connect higher-level
operations to the native host. Keep reusable simulation code in
[the shared library](../../core/lantern/README.md) so web and native
games can exercise the same rules. See [the Lantern guide](../../docs/lantern.md).
