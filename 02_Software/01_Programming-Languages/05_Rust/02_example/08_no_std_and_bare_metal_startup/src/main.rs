// Purpose : a program without operating system and without crates: entry in assembly,
//           .data and .bss, output through a UART, a panic handler.
// Target  : riscv32imac-unknown-none-elf, QEMU machine "virt"; memory map in link.x.
// Checked : edition 2024; built with Rust 1.97.1, run in QEMU 11.2, not on a chip.
// Run     : cargo run        (in this folder; needs qemu-system-riscv32)
// Expected output:
//
//     hello from no_std
//     .data 42, .bss 0
//     after change: 43 and 1
//     panic at line 110: index out of bounds: the len is 3 but the index is 3

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::fmt::{self, Write};
use core::hint::black_box;
use core::panic::PanicInfo;
use core::ptr;
use core::sync::atomic::{AtomicU32, Ordering};

// Runs before any Rust code: until .data and .bss are ready, Rust must not start.
global_asm!(
    ".section .text.start",
    ".globl _start",
    "_start:",
    "    la   sp, __stack_top",
    "    la   t0, __data_start",
    "    la   t1, __data_end",
    "    la   t2, __data_load",
    "1:  bgeu t0, t1, 2f", // copy .data from flash to RAM
    "    lw   t3, 0(t2)",
    "    sw   t3, 0(t0)",
    "    addi t0, t0, 4",
    "    addi t2, t2, 4",
    "    j    1b",
    "2:  la   t0, __bss_start",
    "    la   t1, __bss_end",
    "3:  bgeu t0, t1, 4f", // fill .bss with zero
    "    sw   zero, 0(t0)",
    "    addi t0, t0, 4",
    "    j    3b",
    "4:  call rust_main", // never returns
);

const UART_DATA: *mut u8 = 0x1000_0000 as *mut u8;
const UART_STATUS: *const u8 = 0x1000_0005 as *const u8;
const TEST_DEVICE: *mut u32 = 0x0010_0000 as *mut u32;

struct Uart;

impl Write for Uart {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            // SAFETY: these are the addresses of the UART of this machine.
            unsafe {
                while ptr::read_volatile(UART_STATUS) & 0x20 == 0 {} // sender is busy
                ptr::write_volatile(UART_DATA, byte);
            }
        }
        Ok(())
    }
}

/// Ends QEMU; on a real chip this would be a reset.
fn power_off(code: u32) -> ! {
    // SAFETY: address of the test device; 0x5555 is "pass", 0x3333 "fail" with a code.
    unsafe {
        ptr::write_volatile(
            TEST_DEVICE,
            if code == 0 {
                0x5555
            } else {
                code << 16 | 0x3333
            },
        )
    };
    loop {
        core::hint::spin_loop();
    }
}

static INITIALISED: AtomicU32 = AtomicU32::new(42); // .data
static ZEROED: AtomicU32 = AtomicU32::new(0); // .bss

// SAFETY: the only symbol of this name; called once by the assembly above.
#[unsafe(no_mangle)]
extern "C" fn rust_main() -> ! {
    let mut out = Uart;
    let _ = writeln!(out, "hello from no_std");
    let (data, bss) = (&INITIALISED, &ZEROED);
    let _ = writeln!(
        out,
        ".data {}, .bss {}",
        data.load(Ordering::Relaxed),
        bss.load(Ordering::Relaxed)
    );
    data.fetch_add(1, Ordering::Relaxed);
    bss.fetch_add(1, Ordering::Relaxed);
    let _ = writeln!(
        out,
        "after change: {} and {}",
        data.load(Ordering::Relaxed),
        bss.load(Ordering::Relaxed)
    );

    let table = [1, 2, 3];
    let index = black_box(3); // the compiler must not see the mistake
    let _ = writeln!(out, "never printed: {}", table[index]);
    power_off(0)
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let line = info.location().map_or(0, |place| place.line());
    let _ = writeln!(Uart, "panic at line {line}: {}", info.message());
    power_off(1)
}
