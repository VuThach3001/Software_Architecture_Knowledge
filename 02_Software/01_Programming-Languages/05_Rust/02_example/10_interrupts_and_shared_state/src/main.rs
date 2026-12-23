// Purpose : a timer interrupt that shares data with the main loop, once through an
//           atomic and once through a mutex that needs a critical section. No crates.
// Target  : riscv32imac-unknown-none-elf, QEMU machine "virt"; memory map in link.x.
// Checked : edition 2024; built with Rust 1.97.1, run in QEMU 11.2, not on a chip.
// Run     : cargo run        (in this folder; needs qemu-system-riscv32)
//           cargo check --features not-sync     (must fail with E0277)
// Expected output:
//
//     interrupts on
//     flag seen after tick 1
//     5 ticks, sum 15
//     interrupts were on: true, inside the section: false

#![no_std]
#![no_main]

mod hardware;

use core::cell::{RefCell, UnsafeCell};
use core::fmt::Write;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicBool, Ordering};
use hardware::{Uart, interrupts_enabled, power_off, wait_for_interrupt};

/// Proof that interrupts are off. Only `with_interrupts_off` can make one.
#[derive(Clone, Copy)]
pub struct Token<'cs>(PhantomData<&'cs ()>);

/// Runs `work` without interrupts and restores the state from before, so calls may nest.
/// This is enough for one core only.
pub fn with_interrupts_off<R>(work: impl FnOnce(Token) -> R) -> R {
    let was_on = hardware::disable_interrupts();
    let result = work(Token(PhantomData));
    if was_on {
        // SAFETY: they were on before, so no outer section is broken.
        unsafe { hardware::enable_interrupts() };
    }
    result
}

/// Data that can be reached only with a token.
pub struct Mutex<T>(UnsafeCell<T>);

// SAFETY: a `Token` exists only while interrupts are off, on a single core.
unsafe impl<T: Send> Sync for Mutex<T> {}

impl<T> Mutex<T> {
    pub const fn new(value: T) -> Self {
        Self(UnsafeCell::new(value))
    }

    /// Shared access only: several tokens may exist, so `T` is usually a `RefCell`.
    pub fn borrow<'cs>(&'cs self, _token: Token<'cs>) -> &'cs T {
        // SAFETY: only shared references are given out.
        unsafe { &*self.0.get() }
    }
}

struct Statistics {
    count: u32,
    sum: u32,
}

static NEW_TICK: AtomicBool = AtomicBool::new(false);
static STATISTICS: Mutex<RefCell<Statistics>> =
    Mutex::new(RefCell::new(Statistics { count: 0, sum: 0 }));

#[cfg(feature = "not-sync")]
static WRONG: RefCell<u32> = RefCell::new(0); // E0277: cannot be shared between threads safely

/// Called by the trap code, with interrupts off.
fn on_timer() {
    with_interrupts_off(|token| {
        let mut statistics = STATISTICS.borrow(token).borrow_mut();
        statistics.count += 1;
        statistics.sum += statistics.count; // two fields that must fit together
    });
    NEW_TICK.store(true, Ordering::Release);
}

fn main() -> ! {
    let mut out = Uart;
    let _ = writeln!(out, "interrupts on");

    while !NEW_TICK.swap(false, Ordering::Acquire) {
        wait_for_interrupt();
    }
    let _ = writeln!(out, "flag seen after tick 1");

    let (count, sum) = loop {
        // copy out quickly, print later: the section stays short
        let copy = with_interrupts_off(|token| {
            let statistics = STATISTICS.borrow(token).borrow();
            (statistics.count, statistics.sum)
        });
        if copy.0 >= 5 {
            break copy;
        }
        wait_for_interrupt();
    };
    let _ = writeln!(out, "{count} ticks, sum {sum}");

    let before = interrupts_enabled();
    let inside = with_interrupts_off(|_| interrupts_enabled());
    let _ = writeln!(
        out,
        "interrupts were on: {before}, inside the section: {inside}"
    );
    power_off(0)
}
