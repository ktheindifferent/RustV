# Read and write AVI packets

Use `use std avi;` for classic [RIFF AVI](https://learn.microsoft.com/en-us/windows/win32/directshow/avi-riff-file-reference) with one RGB bitmap, YUV, MJPEG or PNG video stream and optional interleaved integer PCM audio. The RustV module reads container metadata and constructs headers, packets and an index. It converts raw RGB bitmaps to and from RGBA8. File access and decoding JPEG or PNG packets remain with the caller. Each video packet holds an independent image. The parser rejects CorePNG `PNG1` streams because their packets can depend on earlier frames.

## Pack and locate a frame

This example creates a one-frame movie with a 2 × 2 PNG and 40 ms of silence. It reads the header from a prefix and retrieves the original image without decoding it.

```rustv playground
use std avi;
use std bytes;

fn main() -> result<unit> {
    let png = hex"89504e470d0a1a0a0000000d4948445200000002000000020802000000fdd49a7300000009704859730000000100000001004f25c4d60000000f49444154789c63606060f80fc3ff0112fb03fd59a883f30000000049454e44ae426082";
    let video = avi.Video("png",2,2,25,1);
    let frame = avi.chunk("video",png)?;
    let pcm = avi.Pcm(8000,1,16,16,0);
    let silence = bytes.zeroed(640);
    let audio = avi.chunk("audio",silence)?;
    let sizes = [avi.Chunk("video",bytes.len(png)),avi.Chunk("audio",bytes.len(silence))];
    let ends = avi.envelope(video,some(pcm),sizes)?;
    let file = bytes.join([ends.header,frame,audio,ends.index],b"");
    let info = avi.parse(ends.header,bytes.len(file))?;
    let at = info.start;
    let part = avi.packet(info,at,file[at..at+8])?;
    if file[part.offset..part.offset+part.size]!=png {
        return err("unexpected frame");
    }
    print(f"{info.video.codec} {info.video.width}x{info.video.height} {part.size} bytes");
    ok(())
}
```

```text
png 2x2 93 bytes
```

### `avi.Video`

Describe the codec, pixel width, height, rate and scale. The frame rate in frames per second is rate divided by scale, so `30000,1001` retains a fractional rate. Use dimensions from 1 through 32767 and a rate from 0.001 through 1000. The codecs are `"mjpeg"`, `"png"`, `"bgr24"`, `"bgr24-top"`, `"bgrx32"`, `"bgrx32-top"` and the [YUV layouts](#store-yuv-packets). A PNG writer declares 32 bits per pixel. The decoder must still check each image against the declared dimensions.

### `avi.Pcm`

Describe interleaved PCM by sample rate, channel count, storage bits per sample, significant bits and speaker mask. Each packet must hold whole sample frames. The maximum rate is 768000 Hz, with 1 to 32 channels. Use unsigned 8-bit samples or signed little-endian samples of 16, 24 or 32 bits.

For ordinary stereo, use `avi.Pcm(48000,2,16,16,0)`. For 20-bit 5.1 surround stored in 24-bit slots, use `avi.Pcm(48000,6,24,20,63)`. Set the [speaker mask](https://learn.microsoft.com/en-us/windows/win32/api/mmreg/ns-mmreg-waveformatextensible) to zero for an unspecified layout or set one bit per channel. The reader and writer preserve both the mask and the significant bit count. The writer uses the extensible wave format for more than two channels, more than 16 bits per sample, a nonzero mask or reduced precision.

### `avi.parse`

Supply the file bytes or a prefix through the `movi` tag and the complete file size. The header must fit in 16 MiB. Parsing checks one RIFF, the main header and the [stream headers](https://learn.microsoft.com/en-us/previous-versions/ms779638(v=vs.85)). The video and optional audio stream can occur in either order. The movie data and index need not be resident.

Use the returned `start` and `end` as an absolute half-open byte range. A frame count of zero means the count was omitted. Read packets in file order and check any declared count after the last packet. The parser rejects delayed streams, multiple RIFF segments, disabled tracks and files that require index-based playback.
For a fixed-size video stream, each nonempty packet must contain exactly one sample. The packet reader rejects grouped samples.

### `avi.packet`

Pass the header, the absolute position of a chunk and at least its first eight bytes. Include four more bytes for a `LIST`. Use `offset` and `size` for the payload and `next` for the following chunk, including the pad after an odd length. Cap the number of packets, individual payloads and decoded images to suit your application.

- For `video`, inspect `header.video.codec`. Use `avi.decode_dib` for RGB bitmaps and an image decoder such as [raster](raster.md) for JPEG or PNG. Some MJPEG packets omit their Huffman tables. Use a decoder that supports abbreviated MJPEG frames for those packets. For [YUV](#store-yuv-packets), read the packed samples or planes directly.
- For `repeat`, advance the clock by one frame and display the preceding image again. Reject this packet if there is no earlier frame.
- For `audio`, read complete PCM sample frames using the header's audio format.
- For `record`, visit the child packets inside its payload. Check that each child's `next` stays inside the record and limit nesting.
- For `skip`, advance to `next`. Existing indexes are unnecessary for sequential reading.

### `avi.envelope`

Pass the video format, an optional PCM description and the packet descriptions in file order. Write the returned `header`, all encoded chunks in the same order and the [index](https://learn.microsoft.com/en-us/previous-versions/ms779634(v=vs.85)) in `index`. The header includes the `movi` tag. To keep memory use low, spool chunks while collecting their sizes. Copy the spool between the two returned buffers.

The writer accepts up to 1,048,576 packets within the 32-bit RIFF length. Include at least one video frame and at least one audio packet for a declared audio track. Every video packet is a key frame. The caller chooses the interleaving and audio duration.

## Store YUV packets

Use a `"bitmap"` chunk for each uncompressed 8-bit frame. Set the codec to the lower-case [YUV FourCC](https://learn.microsoft.com/en-us/windows/win32/directshow/yuv-video-subtypes). The writer preserves the supplied pixel bytes. Choose the appropriate color range and matrix when converting these samples to RGB.

| Codec | Packet contents | Chroma block |
| --- | --- | --- |
| `"yuy2"`, `"uyvy"`, `"yvyu"` | Groups of Y0 Cb Y1 Cr, Cb Y0 Cr Y1 or Y0 Cr Y1 Cb | 2 × 1 |
| `"i420"`, `"iyuv"` | Y, Cb and Cr planes | 2 × 2 |
| `"yv12"` | Y, Cr and Cb planes | 2 × 2 |
| `"nv12"`, `"nv21"` | Y plane followed by Cb Cr or Cr Cb pairs | 2 × 2 |
| `"y42b"`, `"y41b"` | Y, Cb and Cr planes | 2 × 1 or 4 × 1 |
| `"y800"`, `"grey"` | One luma plane | none |

Rows have no padding. The three packed codecs require an even width. Round up partial chroma blocks on each axis. A 7 × 5 I420 frame contains 35 luma bytes and two 4 × 3 chroma planes. Pass 59 bytes to `avi.chunk`, which appends one RIFF alignment byte. Both signs of the [bitmap height](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/ns-wingdi-bitmapinfoheader) describe a top-down YUV frame.

```rustv playground
use std avi;
use std bytes;

fn main() -> result<unit> {
    let video = avi.Video("i420",7,5,25,1);
    let samples = bytes.zeroed(35 + 12 + 12);
    let size = avi.Chunk("bitmap",bytes.len(samples));
    let movie = avi.envelope(video,none(),[size])?;
    let frame = avi.chunk("bitmap",samples)?;
    let length = bytes.len(movie.header) + bytes.len(frame) + bytes.len(movie.index);
    let parsed = avi.parse(movie.header,length)?;
    let part = avi.packet(parsed,parsed.start,frame[..8])?;
    print(f"{parsed.video.codec} {part.size} sample bytes in {bytes.len(frame)} bytes");
    ok(())
}
```

```text
i420 59 sample bytes in 68 bytes
```

### `avi.Chunk`

Describe a packet by kind (`"video"` for a compressed image, `"bitmap"` for uncompressed RGB, YUV or grayscale and `"audio"` for PCM) and payload byte count. Exclude the eight-byte packet header and any padding from this count.

### `avi.chunk`

Wrap a nonempty payload with tag `00dc` for a compressed `video`, `00db` for a `bitmap` or `01wb` for `audio`. The function adds the size word and the alignment byte when needed. It leaves the payload unchanged.

## Store RGB pixels directly

A [device-independent bitmap](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/ns-wingdi-bitmapinfoheader) stores blue first and pads each scanline to a multiple of four bytes. In this one-pixel-wide movie the blue pixel is on the bottom row, so its bytes come first. Each row ends with one pad byte.

```rustv playground
use std avi;
use std encoding;

fn main() -> result<unit> {
    let video = avi.Video("bgr24",1,2,24,1);
    let rgba = hex"ff0000ff0000ffff";
    let payload = avi.encode_dib(video,rgba)?;
    print(encoding.hex(payload));
    print(encoding.hex(avi.decode_dib(video,payload)?));
    ok(())
}
```

```text
ff0000000000ff00
ff0000ff0000ffff
```

### `avi.encode_dib`

Convert top-down, opaque RGBA8 into one uncompressed `BI_RGB` payload. Use `"bgr24"` for three bytes per pixel, or `"bgrx32"` for four with a reserved byte set to 255. Both order rows from bottom to top. Add `-top` to either codec for [top-down rows](https://learn.microsoft.com/en-us/windows/win32/directshow/top-down-vs--bottom-up-dibs). Padding bytes are zero. Pass the payload to `avi.chunk("bitmap",payload)?` and use `"bitmap"` in the matching index entry.

### `avi.decode_dib`

Convert one packet payload to top-down RGBA8. Supply the video descriptor from `avi.parse`. The decoder checks the complete padded length, skips any reserved byte and sets every alpha byte to 255. The packet reader accepts either `db` or `dc` video tags and reports the kind as `"video"` for both. Each conversion is limited to 67,108,864 pixels.
