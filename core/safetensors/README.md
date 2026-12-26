# safetensors

Exchange model weights. Import with `use std safetensors;`.

[API guide](../../docs/api/safetensors.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Inspect a mixed archive | `safetensors.source`, `safetensors.build`, `safetensors.parse` |
| Load a batch of rows | `safetensors.encode`, `safetensors.read_slice`, `safetensors.tensors` |

## Source files

[`safetensors.rv`](safetensors.rv)

The [SDK adapter](../../stdlib/modules/safetensors.rs) links the implementation to the native runtime.

## Tests

[`stdlib.safetensors`](../../tests/contracts/stdlib/safetensors.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.safetensors --stage 2
```
