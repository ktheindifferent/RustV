# Numbers and graphs

Inputs for arithmetic, geographic coordinates and graph algorithms. The host harnesses check numeric results across targets.

- [`geo.rv`](geo.rv)
- [`graph.rv`](graph.rv)
- [`graph_matrix.rv`](graph_matrix.rv)
- [`integer_math.rs`](integer_math.rs)
- [`root_function.rv`](root_function.rv) and [`root_compare.rv`](root_compare.rv) compare freestanding square roots against a native reference. Run `make check-scalar-roots`, then `build/check-square-roots --all` for every binary32 bit pattern.

[Program index](../README.md) · [Test drivers](../../README.md)
