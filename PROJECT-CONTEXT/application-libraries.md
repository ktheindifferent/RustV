# Application libraries

Keep public implementations and tests in RustV. The [library guide](library.md#add-or-extend-an-api) lists the compiler, target and guide registrations. For a pure module, the native and web bindings only include the generated translation and its type aliases. Embedded hosts compile the same source. A playground helper must also be in `tools/build_docs.py`. Its imports must work in the interpreter.

## Tensors and dense networks

`core/tensor.rv` validates shape and finiteness before exposing an opaque tensor. Row-major projection uses zero strides for singleton axes so broadcasting does not allocate two expanded operands. The 32-axis and 16,777,216-element limits also apply to computed shapes. Attention stores one score row and omits future positions before computing any dots. Image filters use NHWC inputs and HWIO kernels.

`core/neural.rv` uses the same matrix products for prediction and derivatives. A hidden layer applies its activation after bias. Leave the last layer linear so cross entropy can use log-softmax directly. The parameter order is input by output followed by biases, in layer order. `RVN1` and `RVA1` use distinct headers so an inference-only save cannot silently reset Adam. See the [wire format](../docs/api/neural.md#resume-a-shuffled-epoch) before changing either. The scaler and data order belong to the application.

Run `make compiler build/rustv2`, `python3 tools/contracts.py stdlib.tensor stdlib.neural` and `build/rustv1 run examples/shape_classifier.rv -- build/marks.rvn`. The contracts include numerical derivatives, a resumed short batch, truncated files, index extremes and an independent batched product. The classifier uses held-out noise on the same set of stroke positions. Use `python3 tests/module_targets.py` and `make docs && node tests/docs_api.cjs` for embedded and playground coverage.
