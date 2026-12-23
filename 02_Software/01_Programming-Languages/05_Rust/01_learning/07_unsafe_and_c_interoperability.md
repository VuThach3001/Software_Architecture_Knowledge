---
id: rust-n-07-unsafe-and-c-interoperability
title: Unsafe Rust and C interoperability
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "The Rust Programming Language", section: "Unsafe Rust", url: "https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html" }
    - { title: "The Rust Reference", section: "Behavior considered undefined; External blocks; Type layout: The C representation; Unwinding across FFI boundaries", url: "https://doc.rust-lang.org/reference/" }
    - { title: "The Rustonomicon", section: "Meet Safe and Unsafe; Foreign Function Interface", url: "https://doc.rust-lang.org/nomicon/" }
    - { title: "The Rust Edition Guide", section: "Unsafe extern blocks; Unsafe attributes; Disallow references to static mut", url: "https://doc.rust-lang.org/edition-guide/rust-2024/" }
    - { title: "The Embedded Rust Book", section: "A little C with your Rust; A little Rust with your C", url: "https://docs.rust-embedded.org/book/interoperability/" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: draft
---

# Cornell Notes

## Topic: Unsafe Rust and C interoperability

### Cue Column
- Which five things are allowed only in `unsafe`?
- What does `unsafe` *not* switch off?
- Who is responsible for what at an `unsafe fn`, and who at an `unsafe { }` block?
- What does `#[repr(C)]` guarantee?
- How do you call a C function, and how does C call yours?
- What happens when a panic reaches C code?
- How does a safe wrapper around a C function look?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["Safe Rust<br/>application"] -->|"slice, reference"| W["Safe wrapper<br/>checks the conditions"]
    W -->|"unsafe: pointer, length"| C["C function"]
    C -.->|"callback, extern C"| T["Small Rust function"]
    T -.-> A
```
*Unsafe code stays in a thin layer. Everything above it can rely on the types again.*

**What `unsafe` allows**

1. Read or write through a raw pointer (`*const T`, `*mut T`).
2. Call an `unsafe` function, which includes most C functions.
3. Access a `static mut`.
4. Implement an `unsafe trait`, such as `Send` or `Sync`.
5. Read a field of a `union`.

Everything else stays as it was: borrow checker, types and index checks still work inside the block. `unsafe` means "I have checked the conditions that the compiler cannot check". It does not mean "the rules are off".

**Two sides of the contract**

| Written as | Says | Comment by convention |
|---|---|---|
| `unsafe fn read_at(p: *const u32)` | The *caller* must fulfil conditions | `/// # Safety` with the conditions |
| `unsafe { read_at(p) }` | *I* have fulfilled them | `// SAFETY:` with the reason |

**Undefined behaviour** exists in unsafe Rust as in C: data races, dangling or misaligned pointers, an invalid value (a `bool` with 2, an `enum` with an unknown number), a `&mut T` to something that is also reachable in another way. The last one has no counterpart in C and is easy to miss: do not make a
`&mut` from a raw pointer while other references exist. The tool Miri runs a program in an interpreter and finds many of these errors.

**Raw pointers.** `&raw const x` and `&raw mut x` create them without a reference in between. Creating is safe, reading is not. They may be null, and nobody checks their lifetime.

**`static mut`** is an invitation to a data race. Since edition 2024 a reference to one is an error by default (lint `static_mut_refs`). Use an atomic or a mutex ([note 10](10_interrupts_and_shared_state.md)).

**Calling C** (edition 2024)

```rust
unsafe extern "C" {
    fn sum8(data: *const u8, length: usize) -> u8;
    safe fn record_size() -> usize;
}

fn checksum(data: &[u8]) -> u8 {
    // SAFETY: pointer and length come from the same slice; C only reads.
    unsafe { sum8(data.as_ptr(), data.len()) }
}
```

The compiler believes the declaration. A wrong parameter type is not reported; it is undefined behaviour. So for more than a few functions let the tool `bindgen` make the declarations from the C header.

**Being called from C**

```rust
#[unsafe(no_mangle)]
pub extern "C" fn rust_limit(value: i32) -> i32 {
    value.clamp(0, 100)
}
```

`extern "C"` selects the calling convention, `no_mangle` keeps the name. The attribute is marked `unsafe`, because two symbols with the same name would be a disaster that nobody reports. The tool `cbindgen` writes the C header. A panic must not run into C code: at an `extern "C"` function the program is aborted.

**Types at the border**

| C | Rust |
|---|---|
| `uint32_t`, `float` | `u32`, `f32` |
| `int`, `long`, `char` | `core::ffi::c_int`, `c_long`, `c_char`: the size depends on the target |
| `struct` | `#[repr(C)] struct`: same order, same padding |
| `const char *` | `CStr`; a literal is written `c"text"` |
| `T *` that may be `NULL` | `Option<&T>` or `Option<NonNull<T>>` |
| Function pointer that may be `NULL` | `Option<extern "C" fn(…)>` |
| `enum` from C | An integer, then `TryFrom` |

Without `#[repr(C)]` the order of the fields is open. `struct { a: u8, b: u32, c: u8 }` has 8 bytes in Rust 1.100, and 12 with `repr(C)`. A `&str` has no zero at its end, so it is no C string.

**Memory from the other side** must go back to where it came from: never `free` a `Box`, never drop a `malloc` pointer. Offer a pair of functions, `…_new` and `…_free`.

#### 2. In the Reference Package
No Rust is recorded there. It shows, however, where a second language would meet the C code: the link takes several archives, some of them prebuilt ([C: static libraries](../../01_C/01_learning/27_static_and_shared_libraries.md)). A Rust library of the crate type `staticlib` is an archive too. The linker there
can compare declarations between files ([C: storage classes and linkage](../../01_C/01_learning/10_storage_classes_and_linkage.md)); whether it could check a Rust archive is open (to verify).

#### 3. Worked Example
[ffi.rs](../02_example/07_unsafe_and_c_interoperability/ffi.rs) and [checksum.c](../02_example/07_unsafe_and_c_interoperability/checksum.c) call each other:

```text
sum8 of [250, 5, 3] = 2, of nothing = 0
Record: 8 bytes in Rust, 8 in C
bytes seen by the callback: [18, 52, 86, 120]
C called Rust: 150
```

1. *Wrapper:* `checksum` takes a slice, so pointer and length always fit together. An empty slice gives a valid pointer and length 0.
2. *Layout:* both sides report the size of `Record`. Such a test finds a changed header early.
3. *Callback:* C knows only `void *context`. The function `collect` turns it back into the vector. That is correct only because `bytes_of` passes exactly this type.
4. *Back again:* C calls `rust_limit` for 50 and 900: 50 + 100 = 150.

#### 4. Elsewhere

| Language | Calls C | Price |
|---|---|---|
| C++ | Directly, with `extern "C"` | None |
| Go | cgo | Slower call, C toolchain needed |
| Python | `ctypes`, extension modules | Conversion of each value |
| Zig | Reads C headers itself | None |

**Related**
- [02 Borrowing](02_ownership_borrowing_and_lifetimes.md) · [03 Enums from numbers](03_types_enums_and_pattern_matching.md) · [09 Registers](09_registers_pac_and_hal.md) · [10 Shared state](10_interrupts_and_shared_state.md)
- [C: packing data](../../01_C/01_learning/15_packing_data_and_bit_fields.md)

### Summary Section
(I write this part myself, from memory, after practising.)
