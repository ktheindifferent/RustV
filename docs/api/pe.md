# Inspect PE files and build EFI applications

A relative virtual address (RVA) counts bytes from the image base in memory. A file offset counts from the first byte on disk. The two usually differ. See the [PE format](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format) for the directory and section fields.

## Emit a relocatable application

This tiny x64 function returns zero. A read-only section holds its address. The firmware needs the location of that pointer when it loads the file away from its preferred base. For a full RustV kernel use the [UEFI linker](uefi.md).

```rustv playground
use std pe;
use std encoding;
use std bytes as buf;

fn main() -> result<unit> {
    let code = pe.Section(".text", 4096, 3, true, false, hex"31c0c3");
    let data = pe.Section(".rdata", 8192, 8, false, false, encoding.u64_le(0x401000));
    let file = pe.efi_x64(0x400000, 4096, [code, data], [8192])?;
    let exe = pe.parse(file)?;
    let h = pe.header(exe);
    let regions = pe.sections(exe);
    let location = option_ok_or(pe.offset(exe, h.entry, 3), "missing instructions")?;
    print(f"PE{h.bits} / subsystem {h.subsystem}");
    print(f"{buf.len(file)} bytes, entry at file offset {location}");
    print(regions[2].name + " fixes RVA " + int_text(pe.relocations(exe)?[0]));
    ok(())
}
```

```text
PE64 / subsystem 10
2048 bytes, entry at file offset 512
.reloc fixes RVA 8192
```

### `pe.Section`

Describe a section with a unique name of one to eight nonzero UTF-8 bytes, an RVA, a nonzero virtual size, execute and write flags, and initial content. Any remaining space is zero-filled at load time.

### `pe.efi_x64`

Write a PE32+ EFI application with a 64 KiB aligned base, 4 KiB sections and 512-byte file alignment. Supply one to 64 sections in consecutive page order, beginning at RVA 4096. The entry must lie in initialized executable code. A writable section cannot be executable.

Pass the RVAs of initialized eight-byte pointers for the generated `.reloc` directory. With no pointers the image is fixed at its preferred base. File and image sizes are limited to 128 MiB. Relocation locations must be disjoint.

### `pe.parse`

Read a PE32 or PE32+ image of at most 128 MiB with up to 96 sections. Check alignment, table extents, region overlap, the entry point and the relocation directory range. This is a structural reader. It does not resolve imports or verify signatures.

### `pe.header`

Read architecture, pointer width, subsystem, preferred base, entry RVA, file and section alignment, and image and header sizes.

### `pe.sections`

List the output regions in address order, including the file padding for each stored region. The in-memory extent is reported separately.

### `pe.offset`

Translate the whole requested RVA range to a file offset, including ranges in the headers. A range that crosses a section boundary, enters a zero-filled tail or lies solely in file padding returns `none()`.

### `pe.relocations`

Return the sorted RVAs of up to 262,144 absolute pointer fixups. Support HIGHLOW for PE32 and DIR64 for PE32+. Skip padding entries. Reject unsupported kinds, invalid blocks, overlapping locations and targets outside stored section bytes.
