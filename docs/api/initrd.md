# Pack files for a kernel

Use `std initrd` to prepare configuration, fonts and other small files before boot. The [kernel guide](../kernels.md#pack-named-boot-files) shows how to attach them to an EFI application. The [borrowed reader](native.md#read-named-boot-files) handles the same format in a freestanding program.

## Open a boot archive

The paths inside an archive are case-sensitive UTF-8 strings. The writer supplies the missing `etc` directory here. It also sorts paths, so the output is reproducible when you change the order of the inputs.

```rustv playground
use std initrd;
use std encoding;

fn main() -> result<unit> {
    let image = initrd.build([
        initrd.file("etc/display", b"scale=2"),
        initrd.directory("run"),
        initrd.Source("start", false, 493, 0, b"go")
    ], true)?;
    let files = initrd.parse(image)?;
    let some(start) = initrd.stat(files, "start") else { return err("missing start"); };
    let program = encoding.text(initrd.read(files, start.name)?)?;
    let scale = encoding.text(initrd.read_range(files, "etc/display", 6, 1)?)?;
    let count = list_len(initrd.entries(files));
    print(f"{count} entries");
    print(f"{program} at scale {scale}");
    ok(())
}
```

```text
4 entries
go at scale 2
```

### `initrd.Source`

Supply a name, directory flag, permissions, modification time and contents. Use the low nine permission bits and unsigned 32-bit seconds since the Unix epoch. Directories require empty data. For example, 493 decimal is octal 0755.

### `initrd.file`

Make a regular file with permissions 0644 and time zero. Use a relative name with at most 64 slash-separated components, 255 bytes per component and 4,095 bytes overall. Omit empty parts, `.`, `..`, colons, backslashes and ASCII control characters. The top-level name `TRAILER!!!` is reserved.

### `initrd.directory`

Make a directory with permissions 0755 and time zero. Use this to preserve an empty directory. A directory can also be supplied explicitly to set metadata on a parent.

### `initrd.build`

Create an uncompressed [cpio archive](https://docs.kernel.org/driver-api/early-userspace/buffer-format.html) with up to 1,024 entries including generated parents. The complete archive, including its trailer and zero padding to a 512-byte boundary, must fit in 32 MiB. Duplicate paths and files used as parents fail the build.

Pass `false` for `newc` (070701) or `true` for `crc` (070702). The latter stores a sum of the payload bytes modulo 2³². The name is historical. This simple sum provides no authentication. Both variants assign consecutive inode numbers in path order, with user and group IDs set to zero.

### `initrd.parse`

Validate and index one bounded archive in memory. The reader accepts either header format, verifies sums where present and requires a `TRAILER!!!` record followed only by zeros. It accepts a conventional `.` directory and strips a single leading `./` on other names before checking duplicates. Parent directories can be implicit. Regular files with multiple links, symbolic links, devices, compression and concatenated archives are unsupported.

### `initrd.entries`

Return the metadata in archive order. Names have the normalized spelling used for lookup. The list includes explicit directory records.

### `initrd.stat`

Look up a file or directory by exact normalized name. Missing entries return `none()`.

### `initrd.read`

Read a regular file, including an empty one. A missing file or a directory returns an error.

### `initrd.read_range`

Read a byte range by offset and count. An empty range at the end is allowed. A range extending beyond the file fails.
