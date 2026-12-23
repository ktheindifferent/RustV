# Read and build partitioned disks

`std disk` works on image bytes. It never opens a block device. Sectors are zero-based and partition slots start at one. The [UEFI GPT format](https://uefi.org/specs/UEFI/2.11/05_GUID_Partition_Table_Format.html) defines the primary and backup headers, entry arrays and protective MBR. To inspect a real image file, see the [read-only example](../../examples/os/inspect.rv).

## Build and inspect a small disk

Create a 64 KiB test image with an empty second slot. Slot three holds a small payload followed by zero padding. Use unique identifiers for each real disk and partition you create.

```rustv playground
use std disk;

fn main() -> result<unit> {
    let id = "1324b1c8-aca1-445f-9039-d63a4c29c28a";
    let part = "748217c2-37be-4ef9-a08b-caccdf4ada73";
    let kind = disk.decode_guid(disk.encode_guid(disk.efi_type())?)?;
    let entry = disk.Partition(3, kind, part, "Lab", 40, 16, 0);
    let raw = disk.build(512, 128, id, [disk.Volume(entry, b"demo")])?;
    let drive = disk.parse(raw, 512)?;
    let h = disk.header(drive);
    let volume = disk.partitions(drive)[0];
    let legacy = disk.mbr(raw, 512)?;
    let data = disk.content(drive, volume.slot)?;
    if data != disk.sectors(raw, 512, volume.start, volume.sectors)? ||
        data[..4] != b"demo" { return err("missing payload"); }
    print(f"{h.sectors} sectors, MBR type {legacy[0].kind}");
    print(f"slot {volume.slot} is {volume.name}");
    ok(())
}
```

```text
128 sectors, MBR type 238
slot 3 is Lab
```

### `disk.Partition`

Describe one GPT slot with a type GUID, unique partition GUID, name of up to 36 UTF-16 units, first sector, positive sector count and attribute bits. Keep names free of embedded zeros. Partition ends must fit the usable range.

### `disk.Volume`

Pair the descriptor with the initial partition contents. Empty contents reserve the slot and its extent. Short contents are padded with zeros.

### `disk.build`

Write a protective MBR, two GPTs with matching CRC-32 checksums and the supplied volumes. The writer uses 128 slots of 128 bytes each. Repeated slots, overlapping partitions, nil or duplicate partition identifiers and oversized payloads fail before writing the image. Logical sector sizes can be 512, 1024, 2048 or 4096 bytes. Images are limited to 128 MiB.

### `disk.parse`

Validate both GPT 1.0 headers, their sector bounds, table checksums, partition spans, identifiers and UTF-16 names. A single valid copy suffices for reading. Two valid but inconsistent copies fail. The reader accepts up to 4096 entries with power-of-two widths from 128 to 4096 bytes and a table of at most 4 MiB. A kernel can [request just the GPT sectors](native.md#read-gpt-sectors-on-demand) from a larger disk.

### `disk.header`

Return the layout and status of the primary GPT, backup GPT and protective MBR. Check all three flags when validating a newly built disk.

### `disk.partitions`

List occupied entries in slot order. Empty slots are skipped. Use each entry's `slot` to look up data.

### `disk.content`

Read the complete partition in the numbered slot, including unused space. A missing slot returns an error.

### `disk.mbr`

Read up to four nonoverlapping primary MBR entries and check statuses and extents. A type of 238 (0xEE) protects GPT data. Extended partition chains are outside this reader.

### `disk.sectors`

Read whole sectors from a nonempty image up to 128 MiB. An empty range at the end is valid. A fractional final sector or an extent outside the file returns an error.

### `disk.encode_guid`

Convert a GUID in hyphenated 8-4-4-4-12 hexadecimal form to 16 bytes in EFI field order.

### `disk.decode_guid`

Read exactly 16 bytes in EFI field order and return a lowercase hyphenated GUID.

### `disk.efi_type`

Return the EFI System Partition type identifier. Use a distinct, unique GUID for the partition itself.

## Wrap a filesystem

The [kernel compiler](../kernels.md#build-a-boot-disk) puts a complete EFI application under `EFI/BOOT`. This smaller native example wraps a data volume to show how the partition offsets work. It has no boot program.

```rustv
use std disk;
use std fat;
use std bytes as buf;

fn main() -> result<unit> {
    let fs = fat.build(16, 8192, 2048, 42, "LAB", [])?;
    let raw = disk.efi_disk(fs, "1324b1c8-aca1-445f-9039-d63a4c29c28a",
        "748217c2-37be-4ef9-a08b-caccdf4ada73")?;
    print(f"{buf.len(raw)} bytes");
    ok(())
}
```

```text
6291456 bytes
```

### `disk.efi_disk`

Wrap whole 512-byte sectors in a single EFI System Partition. The first sector is 2048 and one MiB follows the partition for the backup and padding. Supply at most 126 MiB. This function preserves the supplied filesystem bytes. It does not check their format. The complete image exceeds the playground's buffer limit.
