# audio

Play a WAV file. Import with `use std audio;`.

[API guide](../../docs/api/audio.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Wait for a sound to finish | `audio.play_wav` |

## Source files

[`audio.rv`](audio.rv) [`audio_device.rv`](audio_device.rv) [`sound.rv`](sound.rv)

## Tests

[`stdlib.audio`](../../tests/contracts/stdlib/audio.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.audio --stage 2
```
