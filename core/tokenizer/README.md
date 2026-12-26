# tokenizer

Tokenize bytes and text. Import with `use std tokenizer;`.

[API guide](../../docs/api/tokenizer.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Learn pairs from samples | `tokenizer.train`, `tokenizer.size`, `tokenizer.merges` |
| Map IDs to source bytes | `tokenizer.vocabulary`, `tokenizer.encode`, `tokenizer.spans` |
| Decode one token at a time | `tokenizer.decoder`, `tokenizer.feed`, `tokenizer.finish` |
| Save a vocabulary | `tokenizer.write`, `tokenizer.read` |

## Source files

[`tokenizer.rv`](tokenizer.rv)

The [SDK adapter](../../stdlib/modules/tokenizer.rs) links the implementation to the native runtime.

## Tests

[`stdlib.tokenizer`](../../tests/contracts/stdlib/tokenizer.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.tokenizer --stage 2
```
