# Device playback

[lib.rs](lib.rs) coordinates device output. [ALSA](alsa.rs),
[Audio Queue](audio_queue.rs) and [WaveOut](wave_out.rs) supply platform
implementations. See [the device tests](../../tests/library/audio_device.py)
and [the media fixtures](../../tests/programs/media/README.md) for
hardware-independent checks.
