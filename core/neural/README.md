# neural

Train a dense network. Import with `use std neural;`.

[API guide](../../docs/api/neural.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Inspect a prediction | `neural.from_parameters`, `neural.parameter_count`, `neural.widths` |
| Train one batch | `neural.initialize`, `neural.one_hot`, `neural.loss` |
| Resume a shuffled epoch | `neural.epoch`, `neural.encode`, `neural.decode` |
| Scale features and assess predictions | `neural.fit_scaler`, `neural.standardize`, `neural.unscale` |

## Source files

[`neural.rv`](neural.rv)

The [SDK adapter](../../stdlib/modules/neural.rs) links the implementation to the native runtime.

## Tests

[`stdlib.neural`](../../tests/contracts/stdlib/neural.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.neural --stage 2
```
