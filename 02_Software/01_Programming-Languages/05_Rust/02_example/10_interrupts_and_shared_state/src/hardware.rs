//! Start-up, trap entry, timer and UART of the QEMU machine "virt".
//! The start-up part is explained in example 08.

use core::arch::{asm, global_asm};
use core::fmt::{self, Write};
use core::panic::PanicInfo;
use core::ptr;

global_asm!(
    ".section .text.start",
    ".globl _start",
    "_start:",
    "    la   sp, __stack_top",
    "    la   t0, __data_start",
    "    la   t1, __data_end",
    "    la   t2, __data_load",
    "1:  bgeu t0, t1, 2f",
    "    lw   t3, 0(t2)",
    "    sw   t3, 0(t0)",
    "    addi t0, t0, 4",
    "    addi t2, t2, 4",
    "    j    1b",
    "2:  la   t0, __bss_start",
    "    la   t1, __bss_end",
    "3:  bgeu t0, t1, 4f",
    "    sw   zero, 0(t0)",
    "    addi t0, t0, 4",
    "    j    3b",
    "4:  call start_rust",
    // Trap entry: save what a called function may change, call Rust, restore, return.
    ".balign 4",
    "trap_entry:",
    "    addi sp, sp, -64",
    "    sw   ra,  0(sp)",
    "    sw   t0,  4(sp)",
    "    sw   t1,  8(sp)",
    "    sw   t2, 12(sp)",
    "    sw   t3, 16(sp)",
    "    sw   t4, 20(sp)",
    "    sw   t5, 24(sp)",
    "    sw   t6, 28(sp)",
    "    sw   a0, 32(sp)",
    "    sw   a1, 36(sp)",
    "    sw   a2, 40(sp)",
    "    sw   a3, 44(sp)",
    "    sw   a4, 48(sp)",
    "    sw   a5, 52(sp)",
    "    sw   a6, 56(sp)",
    "    sw   a7, 60(sp)",
    "    csrr a0, mcause",
    "    call trap_rust",
    "    lw   ra,  0(sp)",
    "    lw   t0,  4(sp)",
    "    lw   t1,  8(sp)",
    "    lw   t2, 12(sp)",
    "    lw   t3, 16(sp)",
    "    lw   t4, 20(sp)",
    "    lw   t5, 24(sp)",
    "    lw   t6, 28(sp)",
    "    lw   a0, 32(sp)",
    "    lw   a1, 36(sp)",
    "    lw   a2, 40(sp)",
    "    lw   a3, 44(sp)",
    "    lw   a4, 48(sp)",
    "    lw   a5, 52(sp)",
    "    lw   a6, 56(sp)",
    "    lw   a7, 60(sp)",
    "    addi sp, sp, 64",
    "    mret",
);

const TIME: *const u32 = 0x0200_BFF8 as *const u32; // 64-bit counter, 10 MHz in QEMU
const TIME_COMPARE: *mut u32 = 0x0200_4000 as *mut u32; // 64-bit compare value of core 0
const UART_DATA: *mut u8 = 0x1000_0000 as *mut u8;
const UART_STATUS: *const u8 = 0x1000_0005 as *const u8;
const TEST_DEVICE: *mut u32 = 0x0010_0000 as *mut u32;

const TICK: u64 = 100_000; // 10 ms
const TIMER_INTERRUPT: u32 = 0x8000_0007;
const MSTATUS_MIE: u32 = 1 << 3; // all interrupts of this core
const MIE_MTIE: u32 = 1 << 7; // the timer interrupt

fn now() -> u64 {
    // SAFETY: addresses of the timer; the loop catches a carry between the two reads.
    unsafe {
        loop {
            let high = TIME.add(1).read_volatile();
            let low = TIME.read_volatile();
            if TIME.add(1).read_volatile() == high {
                return u64::from(high) << 32 | u64::from(low);
            }
        }
    }
}

fn set_alarm(at: u64) {
    // SAFETY: as above; the high half goes to its maximum first, so no early interrupt.
    unsafe {
        TIME_COMPARE.add(1).write_volatile(u32::MAX);
        TIME_COMPARE.write_volatile(at as u32);
        TIME_COMPARE.add(1).write_volatile((at >> 32) as u32);
    }
}

/// Switches interrupts off and returns whether they were on.
pub fn disable_interrupts() -> bool {
    let status: u32;
    // SAFETY: changes one bit. No `nomem`: the compiler must not move accesses across it.
    unsafe { asm!("csrrc {}, mstatus, {}", out(reg) status, in(reg) MSTATUS_MIE) };
    status & MSTATUS_MIE != 0
}

/// # Safety
/// Must not be called inside a critical section.
pub unsafe fn enable_interrupts() {
    // SAFETY: promised by the caller.
    unsafe { asm!("csrs mstatus, {}", in(reg) MSTATUS_MIE) };
}

pub fn interrupts_enabled() -> bool {
    let status: u32;
    // SAFETY: only reads.
    unsafe { asm!("csrr {}, mstatus", out(reg) status) };
    status & MSTATUS_MIE != 0
}

pub fn wait_for_interrupt() {
    // SAFETY: waits, changes nothing.
    unsafe { asm!("wfi") };
}

// SAFETY: the only symbol of this name; called once by the assembly above.
#[unsafe(no_mangle)]
extern "C" fn start_rust() -> ! {
    set_alarm(now() + TICK);
    // SAFETY: the trap entry is ready, .data and .bss are ready.
    unsafe {
        asm!("la {0}, trap_entry", "csrw mtvec, {0}", out(reg) _);
        asm!("csrs mie, {}", in(reg) MIE_MTIE);
        enable_interrupts();
    }
    crate::main()
}

// SAFETY: the only symbol of this name; called by the trap entry only.
#[unsafe(no_mangle)]
extern "C" fn trap_rust(cause: u32) {
    if cause != TIMER_INTERRUPT {
        panic!("unexpected trap {cause:#x}");
    }
    set_alarm(now() + TICK); // also clears the request
    crate::on_timer();
}

pub struct Uart;

impl Write for Uart {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            // SAFETY: addresses of the UART of this machine.
            unsafe {
                while ptr::read_volatile(UART_STATUS) & 0x20 == 0 {}
                ptr::write_volatile(UART_DATA, byte);
            }
        }
        Ok(())
    }
}

/// Ends QEMU: 0x5555 is "pass", 0x3333 "fail" with a code.
pub fn power_off(code: u32) -> ! {
    let value = if code == 0 {
        0x5555
    } else {
        code << 16 | 0x3333
    };
    // SAFETY: address of the test device.
    unsafe { ptr::write_volatile(TEST_DEVICE, value) };
    loop {
        wait_for_interrupt();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    disable_interrupts();
    let _ = writeln!(Uart, "{info}");
    power_off(1)
}
