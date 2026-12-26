// Purpose : overflow by choice, a newtype, enums with data, exhaustive match, sizes.
// Checked : edition 2024; clippy with Rust 1.97.1, run with 1.100.1.
// Run     : rustc --edition 2024 states.rs && ./states
// Expected output:
//
//     250 + 10: wrapping 4, saturating 255, checked None, overflowing (4, true)
//     300 as u8 = 44, try_from: out of range
//     -1 as u8 = 255, 3.9 as i32 = 3, 1e9 as u8 = 255
//     0x01 -> Off
//     0x02 -> Running at 1200 rpm
//     0x03 -> Fault(7), limp home: true
//     0x09 -> unknown state 9
//     Option<u32> 8 bytes, Option<NonZeroU32> 4, Option<&u8> like a pointer: true

use std::num::NonZeroU32;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Rpm(u16); // a newtype: cannot be mixed up with another u16

#[derive(Debug)]
enum State {
    Off,
    Running { speed: Rpm },
    Fault(u8),
}

#[derive(Debug)]
struct UnknownState(u8);

/// Raw bytes from a bus become a `State` in one place, with a check.
impl TryFrom<[u8; 3]> for State {
    type Error = UnknownState;

    fn try_from(raw: [u8; 3]) -> Result<Self, Self::Error> {
        match raw {
            [0x01, ..] => Ok(State::Off),
            [0x02, high, low] => Ok(State::Running {
                speed: Rpm(u16::from_be_bytes([high, low])),
            }),
            [0x03, code, _] => Ok(State::Fault(code)),
            [other, ..] => Err(UnknownState(other)),
        }
    }
}

fn describe(state: &State) -> String {
    match state {
        State::Off => "Off".to_string(),
        State::Running { speed } if *speed > Rpm(6000) => "Overspeed".to_string(),
        State::Running { speed: Rpm(n) } => format!("Running at {n} rpm"),
        State::Fault(code @ 1..=9) => format!("Fault({code}), limp home: true"),
        State::Fault(code) => format!("Fault({code}), limp home: false"),
    }
}

fn main() {
    let x: u8 = 250;
    println!(
        "250 + 10: wrapping {}, saturating {}, checked {:?}, overflowing {:?}",
        x.wrapping_add(10),
        x.saturating_add(10),
        x.checked_add(10),
        x.overflowing_add(10)
    );

    let big: u32 = 300;
    let text = u8::try_from(big).map_or("out of range".to_string(), |v| v.to_string());
    println!("300 as u8 = {}, try_from: {text}", big as u8);
    println!(
        "-1 as u8 = {}, 3.9 as i32 = {}, 1e9 as u8 = {}",
        -1i32 as u8, 3.9f32 as i32, 1e9f32 as u8
    );

    for raw in [[1, 0, 0], [2, 0x04, 0xB0], [3, 7, 0], [9, 0, 0]] {
        match State::try_from(raw) {
            Ok(state) => println!("{:#04x} -> {}", raw[0], describe(&state)),
            Err(UnknownState(n)) => println!("{:#04x} -> unknown state {n}", raw[0]),
        }
    }

    println!(
        "Option<u32> {} bytes, Option<NonZeroU32> {}, Option<&u8> like a pointer: {}",
        size_of::<Option<u32>>(),
        size_of::<Option<NonZeroU32>>(),
        size_of::<Option<&u8>>() == size_of::<*const u8>()
    );
}
