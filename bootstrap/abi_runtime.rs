// SPDX-License-Identifier: GPL-3.0-only
// Runtime for a RustV static library embedded in a C or C++ program.
// Keep OS services, allocation and the Rust standard runtime out of the link.
#![no_std]
#![deny(improper_ctypes_definitions, unsafe_op_in_unsafe_fn)]

// The C ABI must never unwind through a caller. Keep ordinary RustV arithmetic
// checks enabled and fail closed on a violated precondition.
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    unsafe extern "C" {
        safe fn abort() -> !;
    }
    abort()
}
