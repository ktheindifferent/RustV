# Operating system development

[compile.rv](compile.rv) is a host-side entry point. Compare
[the Finch sources](finch.rv) and [project file](finch.rvp) with
[the browser program](browser.rv) and [its project file](browser.rvp).
[Disk survey](disk_survey.rv) and [the boot card](boot_card.rv)
exercise image handling and startup information. [Pulse](pulse.rv) uses
[returning timer and keyboard interrupts](../../docs/kernels.md#sleep-between-interrupts)
to sleep between updates.

See the [UEFI module](../../docs/api/uefi.md), [disk helpers](../../docs/api/disk.md)
and [native routines](../../core/native/README.md). Use `make check-os`
with the [emulator setup](../../PROJECT-CONTEXT/verification.md) to
exercise images in isolation.
