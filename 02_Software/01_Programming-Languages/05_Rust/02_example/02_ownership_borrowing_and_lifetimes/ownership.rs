// Purpose : move, clone, shared and exclusive borrow, slices, a lifetime, drop order.
// Checked : edition 2024; clippy with Rust 1.97.1, run with 1.100.1.
// Run     : rustc --edition 2024 ownership.rs && ./ownership
// Expected output:
//
//     moved: [1, 2, 3], copy of a number: 7 7
//     length 3, after push [1, 2, 3, 4]
//     header [2, 2], payload [98, 1]
//     longest: engine
//     close port B
//     close port A
//     end of main

struct Port(&'static str);

impl Drop for Port {
    fn drop(&mut self) {
        println!("close port {}", self.0);
    }
}

fn count(data: &[u8]) -> usize {
    data.len() // reads only: a shared borrow is enough
}

fn append(data: &mut Vec<u8>, value: u8) {
    data.push(value); // changes the caller's vector: exclusive borrow
}

/// Splits a frame without copying: both results point into `frame`.
fn split(frame: &[u8]) -> Option<(&[u8], &[u8])> {
    let length = usize::from(*frame.get(1)?);
    Some((frame.get(..2)?, frame.get(2..2 + length)?))
}

/// The result lives as long as the shorter-lived of the two inputs.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

fn main() {
    let first = vec![1u8, 2, 3];
    let mut second = first; // the vector moves; `first` can no longer be used
    let n = 7;
    let m = n; // i32 is Copy: both stay valid
    println!("moved: {second:?}, copy of a number: {n} {m}");

    let before = count(&second);
    append(&mut second, 4);
    println!("length {before}, after push {second:?}");

    let frame = [0x02, 2, 98, 1, 0xFF];
    if let Some((header, payload)) = split(&frame) {
        println!("header {header:?}, payload {payload:?}");
    }

    let name = String::from("engine");
    println!("longest: {}", longest(&name, "ecu"));

    {
        let _a = Port("A");
        let _b = Port("B");
    } // dropped here, the last one first
    println!("end of main");
}
