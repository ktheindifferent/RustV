# Native game and canvas host

The [engine API](../docs/api/engine.md) enters through [engine.rs](engine.rs).
[canvas.rs](canvas.rs) handles the drawing interface. The [Lantern bindings](lantern/README.md)
add RustV drawing and input helpers. [Cargo.toml](Cargo.toml) and
[build.rs](build.rs) describe the remaining native build boundary.

For the separate game engine, see [the pinned Lantern checkout](../stdlib/lantern/).
The [web host](../web/README.md) supplies the browser implementation.
See [the integration notes](../PROJECT-CONTEXT/lantern.md) for shared
assets and the checks to run after changing a frame or event.
