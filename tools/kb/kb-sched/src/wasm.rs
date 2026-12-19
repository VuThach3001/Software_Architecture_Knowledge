//! The WebAssembly interface, with no glue code. The page asks `kb_alloc`
//! for `len` bytes, writes the input JSON there and calls `kb_plan`, which
//! takes that buffer back and returns the result's address (high 32 bits)
//! and length (low 32 bits); the page reads it, then gives it to `kb_free`.
//! Every buffer is a boxed byte slice, so its length is its whole size.
//! See site/practice/sched.js.

fn into_raw(bytes: Box<[u8]>) -> *mut u8 {
    Box::into_raw(bytes).cast::<u8>()
}

/// A buffer for `len` bytes of input.
#[unsafe(no_mangle)]
pub extern "C" fn kb_alloc(len: usize) -> *mut u8 {
    into_raw(vec![0u8; len].into_boxed_slice())
}

/// Gives back a buffer from `kb_plan` (or an unused one from `kb_alloc`).
///
/// # Safety
/// `pointer` and `len` must be a buffer that `kb_alloc` or `kb_plan` gave
/// out and that has not been given back.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kb_free(pointer: *mut u8, len: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(pointer, len)) });
}

/// The plan for the input JSON in a `kb_alloc` buffer, which it takes back.
///
/// # Safety
/// `pointer` and `len` must be a buffer from `kb_alloc(len)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kb_plan(pointer: *mut u8, len: usize) -> u64 {
    let input = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(pointer, len)) };
    let output = super::plan_json(&String::from_utf8_lossy(&input)).into_bytes().into_boxed_slice();
    let length = output.len() as u64;
    ((into_raw(output) as usize as u64) << 32) | length
}
