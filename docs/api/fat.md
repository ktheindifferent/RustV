# Read and build FAT volumes

Use `std fat` for a single volume. For a whole disk, first select a partition with [`disk.content`](disk.md#build-and-inspect-a-small-disk). All operations use bytes in memory. No mounting or raw device access is involved. A [sector reader](native.md#stream-a-fat-file-from-disk) is available to kernels that keep file data on a separate drive. The [kernel guide](../kernels.md#build-a-boot-disk) shows how to boot from a FAT32 system partition.

## Make a small data volume

This example creates a FAT12 volume with two nested files and a directory. Try reading by the short alias from `list_dir`. The small sector count keeps the example inside the playground's 128 KiB buffer limit.

```rustv playground
use std fat;
use std encoding;

fn main() -> result<unit> {
    let raw = fat.build(12, 96, 0, 7, "LAB", [
        fat.Source("Log/Day one.txt", false, b"sample 42"),
        fat.Source("Log/Empty", true, b""),
        fat.Source("Log/INFO", false, b"ok")
    ])?;
    let v = fat.parse(raw)?;
    let g = fat.geometry(v);
    let files = fat.list_dir(v, "/Log")?;
    let note = fat.stat(v, "log/day one.txt")?;
    let chain = fat.chain(v, note.cluster)?;
    let from_alias = fat.read(v, "Log/" + files[0].alias)?;
    if from_alias != b"sample 42" { return err("unexpected contents"); }
    let digits = encoding.text(fat.read_range(v, "/Log/Day one.txt", 7, 2)?)?;
    let report = fat.check(v)?;
    print(f"FAT{g.bits} / {report.files} files / {report.directories} directories");
    print(f"{note.name} takes {list_len(chain)} cluster");
    print(digits);
    ok(())
}
```

```text
FAT12 / 2 files / 3 directories
Day one.txt takes 1 cluster
42
```

### `fat.Source`

Supply a path, a directory flag and the file bytes. Directories require an empty byte string. Use slash-separated names, optionally beginning with one slash. Omit trailing slashes, empty components, `.` and `..`. Each name can contain up to 255 UTF-16 units. Paths have at most 64 components and 16,384 UTF-8 bytes.

### `fat.build`

Create a volume with 512-byte sectors. Request 12, 16 or 32 bits. Try 2880 sectors for a FAT12 floppy, 16,384 for an 8 MiB FAT16 volume or 131,072 for a 64 MiB FAT32 partition. The writer selects a cluster size that yields the requested format. An impossible geometry returns an error.

The hidden sector count is the start of the partition on its disk. Use zero for a bare volume. The serial number is a 32-bit integer. Volume labels use up to eleven uppercase short-name characters with internal spaces allowed. An empty label requests an unlabeled volume.

Missing parent directories are created automatically. Each file has a short alias and may have additional VFAT entries preserving case and Unicode. Duplicates and file or directory conflicts fail. Each run uses both allocation tables, a fixed date of January 1, 1980, and a backup boot sector and free-space summary for FAT32. The same ordered input produces identical bytes. Images have a 128 MiB limit and can contain at most 4096 supplied or inferred entries.

### `fat.parse`

Check the boot sector, volume bounds, cluster geometry, reserved entries and table capacity. The reader accepts 512 through 4096 bytes per sector in powers of two and clusters through 64 KiB. The data-cluster count determines the format as described in the [FAT specification](https://www.ecsdump.net/wp-content/uploads/2020/12/fatgen103.pdf). Mirrored tables must agree on used table bytes. FAT32 with mirroring disabled uses the declared active table.

### `fat.geometry`

Return the BIOS parameter block settings. The hidden sector count is metadata. Supply bytes starting at the volume's boot sector.

### `fat.list_dir`

List immediate children in on-disk order. Use `"/"` for the root. Volume labels, deleted entries and dot links are omitted. The reader decodes short names with code page 437 and checks VFAT ordinal order, UTF-16 and the alias checksum. A broken long-name chain falls back to the short alias.

The reader removes trailing ASCII space bytes (`0x20`) from each part of a short alias and from the boot label. It preserves `0xff`, which decodes to a nonbreaking space. Use the name returned by `list_dir` unchanged when opening a file. Reading a label does not imply that `fat.build` can write it.

### `fat.stat`

Resolve a path by long name or short alias. Comparisons use RustV uppercase mappings. Ambiguous entries fail. A missing component, a file in the middle of the path or an invalid component returns an error.

### `fat.chain`

Follow a real cluster number, starting at two. Reject reserved, bad, free, cyclic or out-of-volume links. Empty files and the fixed FAT12 or FAT16 root normally have cluster zero and no chain.

### `fat.read`

Read a complete file after checking the length of its allocation chain. A directory or file with too many or too few clusters returns an error.

### `fat.read_range`

Read a range in bytes, including across noncontiguous clusters. The complete range must fit. An empty read at the end succeeds. The reader validates the entire chain even for a partial read.

### `fat.check`

Walk all reachable entries and count free, bad and unreachable clusters. The directory count includes the root. A repeated cluster owner, directory cycle or invalid file chain fails. Inspect `lost` to detect unreachable allocations. Traversal is bounded to 65,536 entries including the root and 2 MiB per directory. This check leaves the input unchanged.
