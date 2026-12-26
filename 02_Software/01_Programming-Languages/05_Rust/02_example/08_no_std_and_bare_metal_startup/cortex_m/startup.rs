// Purpose : the start-up of ../src/main.rs for a Cortex-M4F: vector table, FPU,
//           .data and .bss, output through semihosting.
// Target  : thumbv7em-none-eabihf, QEMU machine "mps2-an386"; memory map in link.x.
// Checked : edition 2024; built with Rust 1.97.1, run in QEMU 11.2, not on a chip.
// Build   : rustc --edition 2024 --target thumbv7em-none-eabihf -O -C panic=abort
//           -C link-arg=-Tlink.x -o startup.elf startup.rs        (one line)
// Run     : qemu-system-arm -M mps2-an386 -nographic
//           -semihosting-config enable=on,target=native -kernel startup.elf
// Expected output:
//
//     hello from a Cortex-M4F
//     .data 42, .bss 0
//     1.5 * 2 = 3

#![no_std]
#![no_main]

use core::arch::{asm, global_asm};
use core::fmt::{self, Write};
use core::hint::black_box;
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicU32, Ordering};

// The core itself loads the stack pointer and the address of `reset` from the table.
global_asm!(
    ".section .vectors, \"a\"",
    ".word __stack_top",
    ".word reset",
    ".rept 14", // the other system exceptions
    ".word fault",
    ".endr",
    ".text",
    ".thumb_func",
    ".globl reset",
    "reset:",
    "    ldr  r0, =0xE000ED88", // CPACR: allow access to the FPU
    "    ldr  r1, [r0]",
    "    orr  r1, r1, #0xF00000",
    "    str  r1, [r0]",
    "    dsb",
    "    isb",
    "    ldr  r0, =__data_start",
    "    ldr  r1, =__data_end",
    "    ldr  r2, =__data_load",
    "1:  cmp  r0, r1",
    "    bhs  2f",
    "    ldr  r3, [r2], #4",
    "    str  r3, [r0], #4",
    "    b    1b",
    "2:  ldr  r0, =__bss_start",
    "    ldr  r1, =__bss_end",
    "    movs r3, #0",
    "3:  cmp  r0, r1",
    "    bhs  4f",
    "    str  r3, [r0], #4",
    "    b    3b",
    "4:  bl   rust_main",
    ".thumb_func",
    "fault:",
    "    b    fault",
);

/// Asks the debugger or QEMU for a service. Without one the core stops with a fault.
fn semihosting(operation: u32, argument: usize) {
    // SAFETY: both operations used here only read memory; r0 returns a result.
    unsafe { asm!("bkpt #0xAB", inout("r0") operation => _, in("r1") argument) };
}

fn exit(ok: bool) -> ! {
    semihosting(0x18, if ok { 0x20026 } else { 0x20023 }); // SYS_EXIT
    loop {
        core::hint::spin_loop();
    }
}

struct Host;

impl Write for Host {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            semihosting(0x03, (&raw const byte).addr()); // SYS_WRITEC
        }
        Ok(())
    }
}

static INITIALISED: AtomicU32 = AtomicU32::new(42); // .data
static ZEROED: AtomicU32 = AtomicU32::new(0); // .bss

// SAFETY: the only symbol of this name; called once by the assembly above.
#[unsafe(no_mangle)]
extern "C" fn rust_main() -> ! {
    let (data, bss) = (&INITIALISED, &ZEROED);
    let _ = writeln!(Host, "hello from a Cortex-M4F");
    let _ = writeln!(
        Host,
        ".data {}, .bss {}",
        data.fetch_add(1, Ordering::Relaxed),
        bss.fetch_add(1, Ordering::Relaxed)
    );
    let _ = writeln!(Host, "1.5 * 2 = {}", black_box(1.5f32) * 2.0); // uses the FPU
    exit(true)
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let _ = writeln!(Host, "{info}");
    exit(false)
}
