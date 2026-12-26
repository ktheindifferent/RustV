# Compiler benchmark inputs

[native.rv](native.rv), [native.rs](native.rs) and [native.c](native.c)
provide comparable low-level workloads. [startup.rv](startup.rv)
exercises startup and [updates.rv](updates.rv) exercises collection
updates. Use [the native benchmark driver](../bench_native.py) to build
and time the programs with consistent options.

[Embedded libraries](embedded/README.md) measure translation of small
applications and their imported standard modules with `emit-sync`.

Use [tensor_views.rv](tensor_views.rv) to compare an input image, a
flipped and transposed window of alternate columns, and its dense export.
Build once, then measure each invocation in a separate process.

```sh
build/rustv1 build -O tools/kernels/tensor_views.rv -o build/tensor-views
RUSTV_TENSOR_MODE=input build/tensor-views
RUSTV_TENSOR_MODE=view build/tensor-views
RUSTV_TENSOR_MODE=export build/tensor-views
```

The input contains 12,582,912 doubles. The view and export both report
6,291,456 values. Compare peak resident memory on the same host, allowing
for runtime and allocator variation. The dense export needs 48 MiB of
additional payload.
