// Purpose : a trait with an associated type, static and dynamic dispatch, const generics.
// Checked : edition 2024; clippy with Rust 1.97.1, run with 1.100.1.
// Run     : rustc --edition 2024 sensors.rs && ./sensors
// Expected output:
//
//     coolant: 85 °C
//     battery: 13.8 V
//     broken: no value
//     static dispatch: Ok(85)
//     mean of 4: 25
//     &Coolant like 1 pointer, &dyn Describe like 2: true true

use std::fmt::Display;

trait Sensor {
    const NAME: &'static str;
    type Value: Display;

    fn read(&mut self) -> Result<Self::Value, SensorError>;
}

#[derive(Debug, PartialEq)]
struct SensorError;

struct Coolant {
    raw: u8,
}

impl Sensor for Coolant {
    const NAME: &'static str = "coolant";
    type Value = i16;

    fn read(&mut self) -> Result<i16, SensorError> {
        match self.raw {
            0xFF => Err(SensorError), // the code for "not available"
            raw => Ok(i16::from(raw) - 40),
        }
    }
}

struct Battery {
    millivolt: u16,
}

impl Sensor for Battery {
    const NAME: &'static str = "battery";
    type Value = f32;

    fn read(&mut self) -> Result<f32, SensorError> {
        Ok(f32::from(self.millivolt) / 1000.0)
    }
}

/// A second trait without associated items, so that it can be used as `dyn`.
trait Describe {
    fn describe(&mut self) -> String;
}

struct Line<S> {
    sensor: S,
    unit: &'static str,
}

impl<S: Sensor> Describe for Line<S> {
    fn describe(&mut self) -> String {
        match self.sensor.read() {
            Ok(value) => format!("{}: {value} {}", S::NAME, self.unit),
            Err(_) => "broken: no value".to_string(),
        }
    }
}

/// Static dispatch: one copy of this function for each sensor type.
fn read_twice<S: Sensor>(sensor: &mut S) -> Result<S::Value, SensorError> {
    sensor.read()?;
    sensor.read()
}

/// The buffer size is part of the type; no heap.
struct Mean<const N: usize> {
    values: [u32; N],
    next: usize,
}

impl<const N: usize> Mean<N> {
    const fn new() -> Self {
        Self {
            values: [0; N],
            next: 0,
        }
    }

    fn push(&mut self, value: u32) -> u32 {
        self.values[self.next] = value;
        self.next = (self.next + 1) % N;
        self.values.iter().sum::<u32>() / N as u32
    }
}

fn main() {
    let mut coolant = Line {
        sensor: Coolant { raw: 125 },
        unit: "°C",
    };
    let mut battery = Line {
        sensor: Battery { millivolt: 13800 },
        unit: "V",
    };
    let mut broken = Line {
        sensor: Coolant { raw: 0xFF },
        unit: "°C",
    };

    // different types in one list: only possible with `dyn`
    let lines: [&mut dyn Describe; 3] = [&mut coolant, &mut battery, &mut broken];
    for line in lines {
        println!("{}", line.describe());
    }

    println!("static dispatch: {:?}", read_twice(&mut coolant.sensor));

    let mut mean = Mean::<4>::new();
    let last = [10, 20, 30, 40].map(|v| mean.push(v))[3];
    println!("mean of 4: {last}");

    let pointer = size_of::<usize>();
    println!(
        "&Coolant like 1 pointer, &dyn Describe like 2: {} {}",
        size_of::<&Coolant>() == pointer,
        size_of::<&dyn Describe>() == 2 * pointer
    );
}
