# Portable driver manifest

[Cargo.toml](Cargo.toml) builds [the bootstrap compiler](../../bootstrap/compiler.rs)
with the portable driver configuration. [build.rs](build.rs) supplies
build-time settings. Use [the portable SDK builder](../build_portable_sdk.py)
to assemble the driver with its translated libraries.
