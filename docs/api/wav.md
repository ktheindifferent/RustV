# Read and encode PCM audio

Work with WAV headers and interleaved samples in memory. Use [PCM processing](pcm.md) to mix channels or fade the edges before encoding. Play the result with [audio playback](audio.md) or the [SDL mixer](sdl.md).

## Round-trip a stereo recording

Supply one left and one right sample for each frame. This tiny file has two frames at 8,000 frames per second. Read the header before allocating space for decoded samples.

```rustv
use std wav;

fn main() -> result<unit> {
    let samples = [0.5, -0.5, 0.0, 0.0];
    let encoded = wav.encode_pcm16(8000, 2, samples)?;
    write_bytes("stereo.wav", encoded);
    let file = path("stereo.wav");
    let header = wav.info(file)?;
    let decoded = wav.read_pcm16(file)?;
    print(int_text(header.frames));     // 2
    print(int_text(list_len(decoded))); // 4
    return ok(());
}
```

### `wav.info`

Read the WAV header and return `channels`, `rate` in Hz, `frames` per channel and `bits` per sample. You can compare two `wav.Info` values with `==` or `!=`. The frame count comes from the declared data length. An unreadable or malformed header returns an error. Use `read_pcm16` to check that all the declared samples are present.

### `wav.read_pcm16`

Decode interleaved signed 16-bit PCM samples into floats by dividing each by 32768. Other sample formats and truncated samples return errors.

### `wav.encode_pcm16`

Produce a complete 16-bit PCM WAV buffer. Samples are scaled by 32768, rounded and saturated to signed 16-bit values. Mono and stereo use a 44-byte header. Higher channel counts use a 68-byte extensible PCM header. Use a positive rate, a positive channel count and whole frames. Invalid dimensions or a file too large for WAV return an error.
