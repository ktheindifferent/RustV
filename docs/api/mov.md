# Read and write independent MOV and MP4 frames

Use `use std mov;` to locate pictures and PCM audio in a self-contained movie, or to wrap a sequence of encoded frames. The caller owns the media bytes and chooses how to read or store them. The module follows the [QuickTime File Format](https://developer.apple.com/standards/qtff-2001.pdf) and uses the registered [MPEG-4 object types](https://mp4ra.org/registered-types/object-types) for JPEG and PNG.

## Locate an image and its sound

This movie contains one red pixel and 40 ms of silence. Each row of raw RGB ends on a two-byte boundary, so the pixel is followed by one zero byte. A caller reading a file can inspect each top-level atom and supply only the movie metadata to `mov.index`.

```rustv playground
use std mov;
use std bytes;

fn main() -> result<unit> {
    let silence = bytes.zeroed(640);
    let video = mov.Video("rgb24",1,1,25,1);
    let frame = mov.encode_rgb(video,hex"ff0000ff")?;
    let audio = mov.Pcm(8000,1,16,false);
    let plan = [mov.Chunk("video",bytes.len(frame)),mov.Chunk("audio",bytes.len(silence))];
    let wrap = mov.envelope("mov",video,some(audio),plan)?;
    let file = bytes.join([wrap.header,frame,silence,wrap.index],b"");
    let full = mov.parse(file,true)?;
    let size = bytes.len(file);
    let first = mov.atom(file[..8],0,size)?;
    let at = first.end;
    let media = mov.atom(file[at..at+16],at,size)?;
    let info = mov.index(wrap.index,media.start,media.end,true)?;
    let sample = info.frames[0];
    let pixel = mov.decode_rgb(info.video,file[sample.offset..sample.offset+sample.size])?;
    if full!=info || pixel!=hex"ff0000ff" {
        return err("unexpected frame");
    }
    print(f"{info.video.codec} {sample.size} bytes, {info.sound[0].size} bytes of audio");
    ok(())
}
```

```text
rgb24 4 bytes, 640 bytes of audio
```

### `mov.Video`

Supply the codec, width, height, time scale and ticks per picture. The last two integers describe the frame rate as a ratio. For example, `mov.Video("mjpeg",720,480,30000,1001)` preserves a fractional rate. The reader accepts one constant-rate image track with square pixels, no rotation and at most a single whole-track edit at normal speed.

| Codec | One picture |
| --- | --- |
| `"mjpeg"` | An independent JPEG packet. Use [raster](raster.md) for image decoding. |
| `"png"` | A complete PNG image. |
| `"rgb24"` | RGB bytes in top-down rows, each padded to an even byte count. |
| `"argb"` | Alpha, red, green and blue in top-down pixel order. |
| `"uyvy"` | Four bytes U, Y₀, V, Y₁ per pixel pair. The width must be even. |
| `"yuy2"` | Four bytes Y₀, U, Y₁, V per pixel pair. The width must be even. |

### `mov.decode_rgb`

Convert a complete `"rgb24"` or `"argb"` picture to top-down RGBA8. RGB24 padding is skipped and its pixels are opaque. ARGB retains its alpha values.

### `mov.encode_rgb`

Convert a complete RGBA8 frame to the specified raw RGB format. RGB24 requires opaque pixels and writes zero row padding. Choose ARGB to keep transparency. For odd widths ARGB also avoids a compatibility issue with players that interpret RGB24 row padding as pixels.

### `mov.Pcm`

Specify the sample rate in Hz, channel count, bits per sample and whether multi-byte samples are big-endian. Use one or two channels at 1–65,535 Hz. For unsigned 8-bit samples pass `false`. The 16-, 24- and 32-bit formats use signed integers in the specified byte order. Channels are interleaved. The module keeps the original audio bytes and reports each contiguous block.

### `mov.Chunk`

Describe one video picture or one block of whole PCM sample frames with `"video"` or `"audio"` and its exact byte count. Include internal row padding for raw RGB. Write each payload in plan order without a chunk header or extra padding.

### `mov.atom`

Pass the beginning of an atom, its absolute position and the complete file size. Supply at least eight bytes for a normal header or sixteen for an extended size. The returned `kind` is a four-byte code. The payload occupies `start..end`, and `end` is the absolute position of the next atom. A top-level zero size extends to the end of the file.

### `mov.index`

Provide a complete, explicitly sized `moov` atom including its header, the first payload position and exclusive end of the single `mdat` atom, and a flag requesting audio. The returned frame and audio lists contain absolute file offsets and byte counts. Each list follows playback order, even when the two tracks are interleaved. With `false` the module ignores audio tracks, including unsupported audio formats.

The reader checks local data references, sample sizes, offsets, timing and selected track boundaries. It does not read or decode the picture or sound bytes. Use a different demultiplexer for fragmented movies, external media, compressed audio, variable frame rates, video that depends on other frames, or edits that change the presentation.

### `mov.parse`

Pass a complete movie and the audio flag. This finds the metadata on either side of the media and calls `mov.index`. To work with large files, use `mov.atom` to skip the media and read the metadata separately. Reject multiple media extents and movie fragments on that path as well.

### `mov.envelope`

Supply `"mov"` or `"mp4"`, a video description, optional PCM and the payload plan. Write `header`, the planned media bytes and then `index`. Use MOV for any of the listed codecs with optional audio. MP4 output accepts only independent JPEG or PNG pictures and no sound. It writes the `mp4v` sample entry with the corresponding object type. Player support for these two MP4 codecs varies.

The reader and writer limit metadata to 16 MiB, image dimensions to 65,535 per side, images to 67,108,864 pixels and individual pictures to 256 MiB. Each table has at most 1,048,576 rows. The writer permits that many input chunks and uses a 1,000 Hz movie clock with a 32-bit duration. Media time scales and per-picture intervals keep their original precision. Large media payloads can use extended atom sizes and 64-bit chunk offsets.
