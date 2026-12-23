// Purpose : volatile register cells, one owner per peripheral, pin states as types,
//           a driver that only knows a trait. The "peripheral" is plain memory.
// Checked : edition 2024; clippy with Rust 1.97.1, run with 1.100.1. No hardware used.
// Run     : rustc --edition 2024 registers.rs && ./registers
//           rustc --edition 2024 --cfg e0599 registers.rs     (must not compile)
// Expected output:
//
//     second take: true
//     mode 0x00000400, out 0x00000020
//     blink: out 0x00000000
//     pin has 0 bytes
//     fake pin: [true, false]

use std::cell::UnsafeCell;
use std::convert::Infallible;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, Ordering};

// ---- what a peripheral access crate (PAC) provides, normally generated ----

#[repr(transparent)]
struct Reg(UnsafeCell<u32>);

impl Reg {
    fn read(&self) -> u32 {
        // SAFETY: the cell is valid and aligned; volatile keeps every access.
        unsafe { self.0.get().read_volatile() }
    }

    fn write(&self, value: u32) {
        // SAFETY: as above; `Gpio` is not Sync, so no other thread writes.
        unsafe { self.0.get().write_volatile(value) }
    }

    fn modify(&self, change: impl FnOnce(u32) -> u32) {
        self.write(change(self.read())); // read, change, write: not atomic
    }
}

#[repr(C)] // order and offsets as in the data sheet: 0x00, 0x04
struct GpioRegs {
    mode: Reg, // two bits per pin, 01 = output
    out: Reg,
}

struct Gpio {
    regs: &'static GpioRegs, // on a chip: made from a fixed address
}

impl Gpio {
    /// Gives the peripheral away once; every later call returns `None`.
    fn take() -> Option<Self> {
        static TAKEN: AtomicBool = AtomicBool::new(false);
        if TAKEN.swap(true, Ordering::AcqRel) {
            return None;
        }
        let memory = Box::new(GpioRegs {
            mode: Reg(UnsafeCell::new(0)),
            out: Reg(UnsafeCell::new(0)),
        });
        Some(Self {
            regs: Box::leak(memory),
        })
    }
}

// ---- what a HAL adds: safe states ----

struct Input;
struct Output;

/// `N` and `Mode` exist only at compile time.
struct Pin<const N: u8, Mode> {
    regs: &'static GpioRegs,
    _mode: PhantomData<Mode>,
}

impl<const N: u8> Pin<N, Input> {
    fn into_output(self) -> Pin<N, Output> {
        let shift = u32::from(N) * 2;
        self.regs
            .mode
            .modify(|m| (m & !(0b11 << shift)) | (0b01 << shift));
        Pin {
            regs: self.regs,
            _mode: PhantomData,
        }
    }
}

// ---- the shape of embedded-hal 1.0: digital::OutputPin, shortened ----

trait OutputPin {
    type Error;
    fn set_low(&mut self) -> Result<(), Self::Error>;
    fn set_high(&mut self) -> Result<(), Self::Error>;
}

impl<const N: u8> OutputPin for Pin<N, Output> {
    type Error = Infallible; // a register write cannot fail

    fn set_low(&mut self) -> Result<(), Infallible> {
        self.regs.out.modify(|v| v & !(1 << N));
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Infallible> {
        self.regs.out.modify(|v| v | 1 << N);
        Ok(())
    }
}

/// A driver for any chip: it knows only the trait.
struct Led<P> {
    pin: P,
}

impl<P: OutputPin> Led<P> {
    fn blink(&mut self) -> Result<(), P::Error> {
        self.pin.set_high()?;
        self.pin.set_low()
    }
}

/// A pin for tests on the PC.
#[derive(Default)]
struct FakePin(Vec<bool>);

impl OutputPin for FakePin {
    type Error = Infallible;

    fn set_low(&mut self) -> Result<(), Infallible> {
        self.0.push(false);
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Infallible> {
        self.0.push(true);
        Ok(())
    }
}

fn main() -> Result<(), Infallible> {
    let gpio = Gpio::take().expect("first call");
    println!("second take: {}", Gpio::take().is_none());

    let pin5: Pin<5, Input> = Pin {
        regs: gpio.regs,
        _mode: PhantomData,
    };
    #[cfg(e0599)]
    pin5.set_high()?; // an input has no set_high
    let mut pin5 = pin5.into_output();
    pin5.set_high()?;
    println!(
        "mode {:#010x}, out {:#010x}",
        gpio.regs.mode.read(),
        gpio.regs.out.read()
    );

    let mut led = Led { pin: pin5 };
    led.blink()?;
    println!("blink: out {:#010x}", gpio.regs.out.read());
    println!(
        "pin has {} bytes",
        size_of_val(&led) - size_of::<&GpioRegs>()
    );

    let mut test = Led {
        pin: FakePin::default(),
    };
    test.blink()?;
    println!("fake pin: {:?}", test.pin.0);
    Ok(())
}
