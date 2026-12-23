# Boot a RustV kernel

Build a freestanding x86-64 program that draws a report in the framebuffer after leaving firmware boot services. Its [source](../examples/os/boot_card.rv) includes a tiny bitmap font. The memory figures and colored cells come from the running machine.

![A RustV kernel showing conventional memory, workspace, display dimensions and the firmware memory map](assets/boot-card.png)

## Build the boot report

Use an x86-64 Linux checkout with the [source toolchain](toolchain.md). This builds a host command and a file named `BOOTX64.EFI`. It leaves the host’s boot configuration alone.

```sh
make compiler-os
mkdir -p build/esp/EFI/BOOT
build/rustv-os examples/os/boot_card.rv -o build/esp/EFI/BOOT/BOOTX64.EFI
```

The Linux SDK also includes `rustv-os` beside `rustv1`. To build the [command](../examples/os/compile.rv) separately, run `rustv1 build examples/os/compile.rv -o rustv-os` and supply `--compiler /path/to/rustv1` if the compiler is elsewhere.

To customize the status line, supply a short file with `--resource`. The example displays up to 49 bytes. Its font covers Latin letters, digits, spaces and a few punctuation marks. A different kernel can use the same resource for arbitrary data up to 32 MiB.

```sh
printf 'HELLO FROM THE RESOURCE FILE' > build/message.txt
build/rustv-os -r build/message.txt examples/os/boot_card.rv -o build/esp/EFI/BOOT/BOOTX64.EFI
```

## Run in QEMU

Use QEMU with an x64 OVMF firmware pair. The following paths are common on Debian. The firmware variables use a temporary snapshot, and the virtual disk is a read-only view of `build/esp`. Close the window when the report appears.

```sh
qemu-system-x86_64 -nodefaults -machine q35,accel=tcg -cpu max -m 256M \
  -nic none -no-reboot -vga std -display gtk -serial none \
  -drive if=pflash,format=raw,unit=0,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
  -drive if=pflash,format=raw,unit=1,snapshot=on,file=/usr/share/OVMF/OVMF_VARS_4M.fd \
  -drive if=virtio,format=raw,readonly=on,file=fat:build/esp
```

For an automated run, `make check-os` uses GNU timeout, the same QEMU machine and no display window. Set `RUSTV_OVMF_CODE` and `RUSTV_OVMF_VARS` to change the firmware paths. The tests check a graphics boot, a headless boot, a static archive and the boot report. A normal image has no QEMU port writes. The test command adds `--emulator` and attaches a debug console and exit device. A trace of `EK` indicates that the adapter reached EFI entry and then the kernel call. The debug exit status is twice the low seven bits of the return value plus one.

## Write a kernel

Define `kernel` with these three parameters, in order. The names are up to you. Every file that uses borrowed buffers needs `use native;`. This example fills the display with gray when one is available and returns a status.

```rustv
use native;

fn kernel(native.Buffer screen, native.View boot, native.Buffer work) -> int {
    if !native.equal(native.slice(boot, 0, 8), b"RUSTVOS1") { return 1; }
    if native.capacity(work) < 64 { return 2; }
    if !native.copy(work, 0, boot, 0, 64) { return 3; }
    let pixels = native.capacity(screen) / 4;
    if !native.fill_u32(screen, 0, pixels, 0x292929) { return 4; }
    return 0;
}
```

Pass one or more `.rv` paths to `rustv-os`. It adds a typed RustV adapter, invokes [`build-lib`](native.md#build-and-runtime) and links the resulting archive in memory. The compiler checks argument and return types. Use integers, fixed-width values, copy records, loops, [native byte windows](api/native.md) and allocation-free math. The compiler still uses its existing Rust backend. There is no hosted process, allocator, console or filesystem in this environment. An arithmetic panic stops the kernel.

To link an existing archive instead, export `kernel` with `export fn`, build it with `rustv1 build-lib kernel.rv -o kernel.a`, then run `rustv-os kernel.a -o BOOTX64.EFI`. A single ELF object also works. The default symbol is `rv_kernel`. Use `--entry NAME` for a different external name. This path requires a trusted object with the exact AMD64 System V calling convention and signature. See [linker limits](api/uefi.md#prepare-an-image-in-memory).

## Understand the handoff

The adapter reads the [EFI system table](https://uefi.org/specs/UEFI/2.11/04_EFI_System_Table.html), requests the current [graphics mode](https://uefi.org/specs/UEFI/2.11/12_Protocols_Console_Support.html), and records the ACPI table address if available. It calls [GetMemoryMap and ExitBootServices](https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html) consecutively, retrying up to three times when the map key changes. It clears the direction flag, disables maskable interrupts and switches to a dedicated stack. Returning from the kernel halts. The loader has no interrupt handlers or scheduler.

The first parameter is a writable view of `pitch × height` pixels, with four bytes per pixel. Use pitch when moving between rows. A machine without a supported direct display gets an empty buffer. The third parameter is a separate zeroed workspace. The image remains live and contains code, globals, resource, map, workspace and stack.

The second parameter starts with a 160-byte header. All fields use little-endian byte order. Addresses are numeric values. Read through the supplied windows and keep their lifetimes within the kernel call.

| Byte offset | Width | Meaning |
| --- | --- | --- |
| 0 | 8 | ASCII `RUSTVOS1` |
| 8, 12 | 4 each | Version 1 and header length |
| 16, 24 | 8 each | Framebuffer address and exposed byte length |
| 32, 36, 40 | 4 each | Width, height and pitch in pixels |
| 44 | 4 | Bytes in memory are RGBX (0), BGRX (1) or no direct display (255) |
| 48, 56 | 8 each | Memory map byte offset within this view and byte length |
| 64, 72 | 8, 4 | Descriptor stride and version |
| 80 | 8 | Last map key, for diagnostics only |
| 88, 96 | 8 each | Relocated image base and in-memory image size |
| 104, 112 | 8 each | Workspace address and byte length |
| 120 | 8 | ACPI root pointer address, or zero |
| 128 | 8 | Kernel stack size in bytes |
| 136, 144 | 8 each | Resource offset within this view and length |
| 152 | 8 | System table address at entry |

Use `native.slice` with the map offset and length. Check that the stride is at least 40 and divides the map length before iterating. Each descriptor starts with a four-byte kind at 0. Its physical address, virtual address, 4 KiB page count and attributes are eight-byte fields at 8, 16, 24 and 32. The example counts only conventional memory (kind 7). It never treats addresses in the map as writable RustV windows.

## Set memory limits

Pass values in bytes, in multiples of 4,096. Increase the map budget if firmware reports that the buffer is too small.

| Flag | Default | Range |
| --- | --- | --- |
| `--workspace` | 4 MiB | 0 through 64 MiB |
| `--stack` | 256 KiB | 64 KiB through 8 MiB |
| `--map` | 256 KiB | 4 KiB through 4 MiB |

This is an unsigned development image tested with QEMU and OVMF. Use disposable virtual machines. Hardware boot, Secure Boot signing, changing the display mode, loading additional objects, installing new page tables and enabling interrupts are outside this example.
