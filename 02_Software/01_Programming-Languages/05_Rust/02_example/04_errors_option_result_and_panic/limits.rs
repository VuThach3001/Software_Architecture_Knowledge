// Purpose : Option to Result, an own error type, `?` with From, a caught panic.
// Checked : edition 2024; clippy with Rust 1.97.1, run with 1.100.1.
// Run     : rustc --edition 2024 limits.rs && ./limits
// Expected output (the panic message itself goes to stderr):
//
//     ok: 85
//     line 1: no '=' found
//     line 2: 'abc' is not a number: invalid digit found in string
//     line 1: 300 is above 150
//     default: 100
//     panic caught: true

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum LimitError {
    NoSeparator,
    NotANumber { text: String, cause: ParseIntError },
    TooHigh(u32),
}

impl fmt::Display for LimitError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NoSeparator => write!(f, "no '=' found"),
            Self::NotANumber { text, cause } => write!(f, "'{text}' is not a number: {cause}"),
            Self::TooHigh(value) => write!(f, "{value} is above 150"),
        }
    }
}

impl std::error::Error for LimitError {}

#[derive(Debug)]
struct FileError {
    line: usize,
    cause: LimitError,
}

fn parse_line(line: &str) -> Result<u32, LimitError> {
    let (_, text) = line.split_once('=').ok_or(LimitError::NoSeparator)?;
    let text = text.trim();
    let value = text.parse().map_err(|cause| LimitError::NotANumber {
        text: text.to_string(),
        cause,
    })?;
    if value > 150 {
        return Err(LimitError::TooHigh(value));
    }
    Ok(value)
}

/// Returns the last limit of the file, or the first error with its line number.
fn parse_file(content: &str) -> Result<Option<u32>, FileError> {
    let mut last = None;
    for (index, line) in content.lines().enumerate() {
        let value = parse_line(line).map_err(|cause| FileError {
            line: index + 1,
            cause,
        })?;
        last = Some(value);
    }
    Ok(last)
}

fn main() {
    for content in ["temp = 85", "temp 85", "a = 1\nb = abc", "temp = 300"] {
        match parse_file(content) {
            Ok(Some(value)) => println!("ok: {value}"),
            Ok(None) => println!("empty file"),
            Err(FileError { line, cause }) => println!("line {line}: {cause}"),
        }
    }

    let limit = parse_file("").ok().flatten().unwrap_or(100);
    println!("default: {limit}");

    let table = [1, 2, 3];
    let index = table.len(); // one too far
    let result = std::panic::catch_unwind(|| table[index]);
    println!("panic caught: {}", result.is_err());
}
