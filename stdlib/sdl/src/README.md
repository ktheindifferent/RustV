# Portable SDL operations

These RustV functions work on values and borrowed buffers. Native adapters
supply the storage. The RustV SDK also compiles the functions for its
[SDL module](https://github.com/ktheindifferent/RustV/blob/main/docs/api/sdl.md).

| Area | Read first |
| --- | --- |
| Geometry and drawing | [Integer rectangles](rect.rv), [floating-point rectangles](frect.rv), [triangle clipping](triangle.rv) and [drawing](draw.rv) |
| Pixels and images | [Formats](formats.rv), [blits](blit.rv), [BMP input](bmp_read.rv) and [BMP output](bmp_write.rv) |
| Audio | [Conversion](audio_convert.rv), [clips](clip.rv), [mixing](mixer.rv), [streaming](audio_stream.rv) and [WAVE chunk scanning](wave_scan.rv) |
| Input and windows | [Event queues](event_queue.rv), [keyboards](keyboard.rv), [gamepads](gamepad.rv) and [window events](window_events.rv) |
| Data and text | [Streams](iostream.rv), [Unicode](unicode.rv), [case folding](casefold.rv) and [URIs](uri.rv) |

Change the original files in RustV-SDL. Compare results using the
[reference tests](https://github.com/ktheindifferent/RustV-SDL/blob/main/docs/baseline.md)
before updating the pinned RustV copy.
