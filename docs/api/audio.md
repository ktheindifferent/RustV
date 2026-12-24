# Play a WAV file

Send an audio file to the default output device from a command-line program. Use the [WAV guide](wav.md) to create a recording or inspect its sample rate.

## Wait for a sound to finish

Save a playable WAV file as `chime.wav` in the working directory. This call waits for playback. To keep a UI responsive, move playback into a separate task and report any failure there.

```rustv
use std audio;

fn main() -> result<unit> {
    audio.play_wav(path("chime.wav"))?;
    print("Playback finished");
    return ok(());
}
```

### `audio.play_wav`

Open a WAV file and play it through the default audio output. Use 8-, 16-, 24- or 32-bit integer PCM or 32-bit floating-point samples. RustV reads the recording in blocks. It tries the default output first, preferring the recording’s rate and a matching multichannel layout. It resamples when needed and sends a mono channel to both stereo speakers. When the device has fewer channels than the file, playback keeps the first channels.

The result reports file, decoder or device failures, including a file that ends before its declared frame count. A successful return means playback has finished. A device that makes no progress for 30 seconds returns an error. Empty recordings finish without opening a device.
