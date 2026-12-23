# Link a RustV kernel for UEFI

Use `std uefi` to turn a freestanding RustV static library or object into an x64 EFI application. The [kernel guide](../kernels.md) covers source builds, memory ownership, the boot record and testing in QEMU.

## Prepare an image in memory

Use [ELF](elf.md) to create a tiny example function that returns zero. Link the global function, embed a resource and inspect the resulting [PE](pe.md) file. This example does not execute any machine instructions from the object.

```rustv playground
use std elf;
use std uefi;
use std pe;

fn main() -> result<unit> {
    let code = elf.Part(".text", 6, 16, hex"31c0c3", 0);
    let entry = elf.Symbol("rv_kernel", 1, 2, 0, 1, 0, 3);
    let obj = elf.relocatable64(62, true, [code], [entry], list<elf.Relocation>())?;
    let kernel = uefi.link(obj, "rv_kernel")?;
    let sizes = uefi.summary(kernel);
    let preset = uefi.defaults();
    let settings = uefi.Options(65536, preset.stack, preset.map_capacity, false);
    let app = uefi.application(kernel, settings, b"welcome")?;
    let image = pe.parse(app)?;
    let header = pe.header(image);
    print(f"Kernel RVA {sizes.entry}, firmware entry {header.entry}");
    print(f"{list_len(pe.sections(image))} sections");
    print(f"{settings.workspace} bytes reserved for work");
    ok(())
}
```

```text
Kernel RVA 8192, firmware entry 4096
4 sections
65536 bytes reserved for work
```

### `uefi.link`

Link the first x86-64 little-endian ELF object defining the requested global function. Accept a relocatable object or a regular `ar` archive, such as the output of `build-lib` on x86-64 Linux. One member must contain the entire kernel. The entry must accept a writable framebuffer, a read-only boot record and a writable workspace and return an `int`. An ELF symbol does not encode the full signature. Use `rustv-os` with source files to type-check it.

The static linker handles 64, PC32, PLT32, GOTPCREL, PC64, GOTPCRELX and REX_GOTPCRELX x86-64 relocations. It supplies abort and a small set of memory routines. It rejects unresolved functions, TLS, writable executable sections and unsupported relocations. Debug and unwind metadata stay out of the loaded program.

### `uefi.summary`

Inspect the kernel entry RVA, page-padded code and constants, writable storage and count of pointer fixups. The first code page contains the firmware adapter.

### `uefi.defaults`

Reserve a 4 MiB zeroed workspace, 256 KiB stack and 256 KiB memory map. QEMU port access is off.

### `uefi.Options`

Choose the workspace, stack, map capacity and whether to enable QEMU ports. Use multiples of 4,096 bytes. The workspace can be empty or up to 64 MiB, the stack 64 KiB through 8 MiB, and the map 4 KiB through 4 MiB. Use `emulator = true` only for the QEMU debug console and exit device.

### `uefi.application`

Build an unsigned EFI application with up to 32 MiB of resource bytes. The linked program is limited to 32 MiB, including reserved code and headers. The final image must fit the [PE writer’s limits](pe.md). A resource can be empty.

The adapter locates the current display and ACPI configuration table, obtains the firmware memory map, exits boot services and calls the program on a dedicated stack with maskable interrupts disabled. Returning from the kernel stops the processor. Emulator mode also writes the return code to the QEMU exit device.

## Link a page setup function

Use `rustv-os --paging` to supply a working [setup function](native.md#set-up-a-paged-efi-handoff). This example checks the extra memory reservation without booting. Its two placeholder functions return zero, so the adapter would stop before installing any tables.

```rustv playground
use std elf;
use std pe;
use std uefi;

fn main() -> result<unit> {
    let code = elf.Part(".text", 6, 16, hex"31c0c331c0c3", 0);
    let start = elf.Symbol("start", 1, 2, 0, 1, 0, 3);
    let setup = elf.Symbol("setup", 1, 2, 0, 1, 3, 3);
    let object = elf.relocatable64(62, true, [code], [start, setup], list<elf.Relocation>())?;
    let program = uefi.link_paged(object, "start", "setup")?;
    let plain = uefi.link(object, "start")?;
    let options = uefi.defaults();
    let app = pe.parse(uefi.application(program, options, b"")?)?;
    let reference = pe.parse(uefi.application(plain, options, b"")?)?;
    let extra = pe.header(app).image_size - pe.header(reference).image_size;
    print(f"{extra / 4096} additional pages");
    ok(())
}
```

```text
257 additional pages
```

### `uefi.link_paged`

Link an entry function and a distinct, trusted setup function from one object. Both must be global symbols in executable storage. Check the [paging guide](../kernels.md#use-four-level-paging) before booting.

The setup function accepts `(native.View boot, native.Buffer tables, int layout, int bits)` and returns the physical PML4 address. The adapter supplies a 1 MiB table arena and the CPU physical address width. The low three 16-bit fields of `layout` contain the page indices of the constants, writable data and boot record relative to the image base. Return `0` to stop. Returning any value other than the second page address also stops the adapter. The linker cannot validate a custom function's type or mappings.
