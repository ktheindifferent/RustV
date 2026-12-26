# Browser runtime

[entry.rs](entry.rs) participates in the compiler's web target.
[lib.rs](lib.rs) hosts browser programs, [game.rs](game.rs) supplies
game integration and [engine_audio.rs](engine_audio.rs) handles sound.
The [console target](console/README.md) shares the library entry point.

See [the playground](../playground/README.md) for the interactive client
and [the native host](../native/README.md) for desktop behavior. Run
`make check-lantern-web` for browser game checks.
