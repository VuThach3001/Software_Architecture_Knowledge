// Purpose : a package with a library crate, a binary crate, a feature and tests.
// Checked : edition 2024; clippy with Rust 1.97.1, run with 1.100.1.
// Run     : cargo run -- 123456789        (in this folder)
//           cargo run --features hex-prefix -- 123456789
//           cargo test
// Expected output of the first two commands:
//
//     F4
//     0xF4
//
// cargo test runs three unit tests and one documentation test.

use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(text) = std::env::args().nth(1) else {
        eprintln!("usage: crctool TEXT");
        return ExitCode::from(2);
    };
    let crc = crctool::crc8(text.as_bytes());
    if cfg!(feature = "hex-prefix") {
        println!("{crc:#04X}");
    } else {
        println!("{crc:02X}");
    }
    ExitCode::SUCCESS
}
