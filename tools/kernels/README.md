# Compiler benchmark inputs

[native.rv](native.rv), [native.rs](native.rs) and [native.c](native.c)
provide comparable low-level workloads. [startup.rv](startup.rv)
exercises startup and [updates.rv](updates.rv) exercises collection
updates. Use [the native benchmark driver](../bench_native.py) to build
and time the programs with consistent options.

[Embedded libraries](embedded/README.md) measure translation of small
applications and their imported standard modules with `emit-sync`.
