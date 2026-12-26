// Purpose : call C from Rust and Rust from C, a shared struct, a callback, safe wrappers.
// Checked : edition 2024; clippy with Rust 1.97.1, run with 1.100.1 and GCC 16.2.
// Run     : gcc -c checksum.c -o checksum.o
//           rustc --edition 2024 -C link-arg=checksum.o ffi.rs && ./ffi
//           (Windows: a *-windows-gnu toolchain, so that both sides use the same linker)
// Expected output:
//
//     sum8 of [250, 5, 3] = 2, of nothing = 0
//     Record: 8 bytes in Rust, 8 in C
//     bytes seen by the callback: [18, 52, 86, 120]
//     C called Rust: 150

use std::ffi::c_void;

#[repr(C)] // same order and padding as the C struct
struct Record {
    id: u8,
    value: u32,
}

type Visit = extern "C" fn(context: *mut c_void, byte: u8);

unsafe extern "C" {
    fn sum8(data: *const u8, length: usize) -> u8;
    fn each_byte(record: *const Record, visit: Visit, context: *mut c_void);
    safe fn record_size() -> usize; // no pointer, no precondition
    safe fn limited_sum(a: i32, b: i32) -> i32;
}

/// Safe wrapper: a slice always has a valid pointer and the right length.
fn checksum(data: &[u8]) -> u8 {
    // SAFETY: pointer and length come from the same slice; C only reads.
    unsafe { sum8(data.as_ptr(), data.len()) }
}

extern "C" fn collect(context: *mut c_void, byte: u8) {
    // SAFETY: `bytes_of` passes a `Vec<u8>` that nobody else uses during the call.
    let bytes = unsafe { &mut *context.cast::<Vec<u8>>() };
    bytes.push(byte);
}

fn bytes_of(record: &Record) -> Vec<u8> {
    let mut bytes = Vec::new();
    let context = (&raw mut bytes).cast::<c_void>();
    // SAFETY: `record` is valid; C keeps neither pointer after it returns.
    unsafe { each_byte(record, collect, context) };
    bytes
}

/// Called from C. A panic here would end the program, it never reaches the C code.
// SAFETY: no other symbol in the program has this name.
#[unsafe(no_mangle)]
pub extern "C" fn rust_limit(value: i32) -> i32 {
    value.clamp(0, 100)
}

fn main() {
    println!(
        "sum8 of [250, 5, 3] = {}, of nothing = {}",
        checksum(&[250, 5, 3]),
        checksum(&[])
    );
    println!(
        "Record: {} bytes in Rust, {} in C",
        size_of::<Record>(),
        record_size()
    );

    let record = Record {
        id: 7,
        value: 0x1234_5678,
    };
    assert_eq!(record.id, 7);
    println!("bytes seen by the callback: {:?}", bytes_of(&record));

    println!("C called Rust: {}", limited_sum(50, 900));
}
