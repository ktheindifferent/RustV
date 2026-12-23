# Read and write device firmware

Use `std firmware` for 32-bit byte addresses. It keeps a sparse image in memory, computes changed pages and converts firmware files. It never opens a device. The [Arduino compiler](arduino.md) produces the program bytes for an AVR board.

## Build an addressed image

Two fragments use addresses 2 and 8. Their gap takes no space in the image. Select a fill value only when reading a flat range.

```rustv playground
use std firmware as fw;
use std encoding;

fn main() -> result<unit> {
    let image = fw.image([fw.Region(8,b"CD"), fw.Region(2,b"AB")], some(2))?;
    let first = fw.regions(image)[0].address;
    let entry = option_ok_or(fw.entry(image), "missing entry")?;
    print(f"{fw.size(image)} bytes from {first}, entry {entry}");
    print(encoding.hex(fw.read(image, 2, 8, 255)?));
    ok(())
}
```

```text
4 bytes from 2, entry 2
4142ffffffff4344
```

### `firmware.Region`

Combine a starting byte address and a nonempty payload. The last byte can be at `0xffffffff`.

### `firmware.image`

Sort the regions, join adjacent ones and check that they do not overlap. An empty image is valid. Supply an optional entry address, even when it lies in another image. The limits are 262,144 input regions and sixteen MiB of defined data.

### `firmware.regions`

Get the normalized regions in ascending address order. Adjacent input fragments now form one region.

### `firmware.entry`

Get the optional 32-bit start address.

### `firmware.size`

Count defined bytes, excluding gaps.

### `firmware.read`

Read `count` bytes starting at `address`, with the specified byte for any missing data. At most sixteen MiB may be requested at once. A read cannot cross the end of the address space.

## Plan a flash update

Expand a sparse region into four-byte pages. The patch changes just two bytes across a boundary. Both surrounding pages keep their original contents.

```rustv playground
use std firmware as fw;
use std encoding;

fn main() -> result<unit> {
    let old = fw.image([fw.Region(0,b"abcdefgh1234")], none())?;
    let patch = fw.image([fw.Region(3,b"XY")], none())?;
    print(int_text(list_len(fw.pages(old, 4, 255)?)));
    for page in fw.changed_pages(old, patch, 4, 255)? {
        let data = encoding.text(page.data)?;
        print(f"{page.address} {data}");
    }
    ok(())
}
```

```text
3
0 abcX
4 Yfgh
```

### `firmware.pages`

Return one aligned region per page touched by the image, filling missing bytes. Page size must be a power of two between one byte and 64 KiB inclusive. The expanded result may contain up to 262,144 pages and sixteen MiB.

### `firmware.changed_pages`

Overlay a patch on the original contents of each touched page and return only pages whose bytes change. An absent original byte has the supplied fill value. Use a complete read-back of the relevant pages if existing bytes must survive an erase. Device-specific erase and programming operations remain the caller's responsibility.

## Exchange Intel HEX files

Use the [Intel HEX record format](https://onlinedocs.microchip.com/oxy/GUID-7D8A7AF1-1129-4D0D-858A-CA1007A87857-en-US-3/GUID-5CA0F9FD-D01F-4E8B-9539-FA9D3FBBC271.html) to share addressed bytes with a programmer or simulator.

```rustv playground
use std firmware as fw;
use std text;

fn main() -> result<unit> {
    let image = fw.image([fw.Region(0,hex"01020304")], none())?;
    let file = fw.ihex(image, 16)?;
    print(text.trim(file));
    if fw.read_ihex(file)? != image { return err("image changed"); }
    ok(())
}
```

```text
:0400000001020304F2
:00000001FF
```

### `firmware.ihex`

Choose from 1 to 255 payload bytes per record. The writer splits at 64 KiB boundaries, emits extended linear address records when necessary and includes a start linear address when present. It finishes with an end record and a newline. At most 262,144 data and address records are allowed.

### `firmware.read_ihex`

Check lengths and checksums. Read data, end, extended segment, start segment, extended linear and start linear records. A segment base is shifted left four bits. A segmented start address becomes a linear entry. Empty lines and CR, LF and CRLF endings are accepted. Overlapping regions, data crossing a 64 KiB window, duplicate starts, a missing end and records after the end are errors. Input is limited to 48 MiB.

## Exchange UF2 blocks

Use [UF2](https://github.com/microsoft/uf2#file-format) when the board's bootloader accepts it. This example tags a short test payload with the [RP2040 family identifier](https://github.com/microsoft/uf2/blob/master/utils/uf2families.json). The test bytes are arbitrary data. A bootable program needs machine code and the startup layout for that chip.

```rustv playground
use std firmware as fw;
use std bytes;
use std encoding;

fn main() -> result<unit> {
    let image = fw.image([fw.Region(0x10000000,b"abcdefgh")], none())?;
    let blocks = fw.uf2(image, some(0xe48bff56), 4)?;
    let first = blocks[..512];
    let loaded = fw.read_uf2(bytes.concat(blocks[512..], first))?;
    print(encoding.hex_int(option_ok_or(loaded.family, "family")?));
    print(int_text(fw.size(loaded.image)));
    ok(())
}
```

```text
e48bff56
8
```

### `firmware.uf2`

Encode an image without a start address as main-flash blocks. Set a nonzero 32-bit family ID when required by the board. Payload capacity must be a multiple of four from 4 through 476. Source addresses and lengths must be four-byte aligned. The final payload of a region can be shorter. If a loader requires full pages, use `firmware.pages` to supply explicit padding before encoding.

### `firmware.read_uf2`

Read 1 to 65,536 complete 512-byte blocks in any order. Check every magic number, index, block count, payload length, target address and family. Duplicate indices, mixed families, non-flash blocks, containers, checksums and extension tags are rejected. Compare the returned family ID against the device before using the image. The UF2 reader checks structure and cannot authenticate the publisher.
