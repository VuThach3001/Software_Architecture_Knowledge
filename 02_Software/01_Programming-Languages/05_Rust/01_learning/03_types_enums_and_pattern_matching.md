---
id: rust-n-03-types-enums-and-pattern-matching
title: Types, enums and pattern matching
kind: concept
packages: [configuration_output]
sources:
  ref:
    - { title: "The Rust Programming Language", section: "Data Types; Defining and Instantiating Structs; Enums and Pattern Matching; Patterns and Matching", url: "https://doc.rust-lang.org/book/" }
    - { title: "The Rust Reference", section: "Numeric types; Operator expressions: Overflow, Type cast expressions; Enumerations; Patterns; Type layout", url: "https://doc.rust-lang.org/reference/" }
    - { title: "Rust standard library", section: "Module core::option: Representation", url: "https://doc.rust-lang.org/core/option/" }
    - { title: "The Rust Edition Guide", section: "let chains in if and while", url: "https://doc.rust-lang.org/edition-guide/rust-2024/let-chains.html" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [Platform_Types.h] }
status: reviewed
---

# Cornell Notes

## Topic: Types, enums and pattern matching

### Cue Column
- What does `250u8 + 10` do in a debug build, and what in a release build?
- Which four method families say what overflow should do?
- When is `as` dangerous, and what is the alternative?
- What can a Rust `enum` do that a C `enum` cannot?
- Why is a `match` without `_` often better?
- Why does `Option<&T>` need no extra memory?
- What is a newtype good for?

### Notes Section

#### 1. Essence

| Type | Meaning |
|---|---|
| `u8` … `u128`, `i8` … `i128` | Exact width, two's complement |
| `usize`, `isize` | As wide as an address; the type of an index |
| `f32`, `f64` | IEEE 754 |
| `bool` | Only `true` and `false`; an integer is no condition |
| `char` | One Unicode character, 4 bytes; not a byte |
| `[T; N]`, `(A, B)` | Array with fixed length, tuple |
| `()`, `!` | "No value", "never returns" |

*Variables are constant unless you write `let mut`, and must have a value before they are read.*

**Overflow is defined, but depends on the build:** a debug build panics, a release build wraps. Do not rely on either; say what you mean:

| Method | `250u8` and 10 | Use |
|---|---|---|
| `wrapping_add` | `4` | Counters, checksums |
| `saturating_add` | `255` | Control values, limits |
| `checked_add` | `None` | Input from outside |
| `overflowing_add` | `(4, true)` | Arithmetic with carry |

**Conversion.** Nothing is converted silently, not even `u8` to `u32`.

| Way | When |
|---|---|
| `u32::from(x)` | Always fits; does not compile otherwise |
| `u8::try_from(x)` | May not fit: returns a `Result` |
| `x as u8` | Never fails: cuts integers (300 becomes 44); a `f32` is limited to the range, NaN becomes 0 |

`as` hides mistakes, because it compiles for nearly every pair of number types. Use it only when cutting is the intention.

**Structs and newtypes.** `struct Rpm(u16);` is a type of its own with the size of a `u16`. Speed and temperature can no longer be mixed up in a call. `#[derive(Debug, Clone, Copy, PartialEq)]` writes the usual functions.
The compiler may reorder fields to save space; `#[repr(C)]` keeps the written order ([note 07](07_unsafe_and_c_interoperability.md)).

**Enums carry data.** Each variant can have its own fields:

```rust
enum State {
    Off,
    Running { speed: u16 },
    Fault(u8),
}
```

A speed exists only in `Running`. In C this would be a tag and a `union`, and nothing would stop you from reading the wrong member. Put into types what belongs together, so that a wrong combination cannot be written.

**`match` must be complete**

```rust
fn text(state: &State) -> String {
    match state {
        State::Off => "off".to_string(),
        State::Running { speed: 0 } => "starting".to_string(),
        State::Running { speed } if *speed > 6000 => "too fast".to_string(),
        State::Running { speed } => format!("{speed} rpm"),
        State::Fault(code @ 1..=9) => format!("limp home, fault {code}"),
        State::Fault(code) => format!("stop, fault {code}"),
    }
}
```

The first arm that fits is taken. If a variant is missing, the program does not compile (E0004). So when a new state is added, the compiler lists all places that must think about it. An arm `_ =>` gives this help away; use it only for real "everything else".

![Four values run through the same match: speed 0, speed 7000, speed 1200 and a fault each stop at a different arm](assets/03_types_enums_and_pattern_matching-match.svg)
*From top to bottom, and the first arm that fits wins. So the special cases stand above the general one.*

**Short forms**

- `if let Some(x) = value { … }`: only one case matters.
- `let Some(x) = value else { return };`: go on in the normal case, leave otherwise.
- `if let Some(x) = value && x > 3 { … }`: a chain of conditions, only in edition 2024.
- `matches!(state, State::Fault(_))`: a pattern as `bool`.

**No null.** `Option<T>` is an enum with `Some(T)` and `None`. The value can be used only after looking. For references and `Box` the compiler uses the impossible address 0 for `None`, so the size stays that of a pointer. The types
`NonZeroU32` and similar work the same way.

**Numbers from outside are not enums.** An `enum` with a value that is not listed is undefined behaviour. Never cast a received byte into an enum with `unsafe`; write a `TryFrom` with a `match`, and the unknown value becomes a normal error.

#### 2. In the Reference Package
The types of known width come from the generated header `Platform_Types.h` ([C: fixed-width types](../../01_C/01_learning/01_fixed_width_and_platform_types.md)). For unpacking bus data it uses neither
unions nor pattern matching: bit position, size and byte order are configured, and the module Com does the work ([C: unions](../../01_C/01_learning/16_unions_and_type_punning.md)). No Rust is recorded there.

#### 3. Worked Example
[states.rs](../02_example/03_types_enums_and_pattern_matching/states.rs) turns three received bytes into a `State`:

```text
0x01 -> Off
0x02 -> Running at 1200 rpm
0x03 -> Fault(7), limp home: true
0x09 -> unknown state 9
Option<u32> 8 bytes, Option<NonZeroU32> 4, Option<&u8> like a pointer: true
```

1. `[0x02, high, low]` is a pattern on an array: it compares the first byte and names the others. 0x04B0 is 1200.
2. `0x09` ends in `Err(UnknownState(9))`. After this one place, the rest of the program sees only valid states.
3. `Option<u32>` needs 8 bytes, because all 32 bits of a `u32` are already in use, and alignment rounds up. `NonZeroU32` leaves the 0 free for `None`.

#### 4. Elsewhere

| | C | C++ | Go |
|---|---|---|---|
| Signed overflow | Undefined | Undefined | Wraps |
| "One of these, with data" | Tag and `union` | `std::variant` | Interface and type switch |
| Forgotten case | Warning at most | Warning at most | Not reported |
| "No value" | `NULL`, magic number | `std::optional` | `nil`, second result |

**Related**
- [04 Option and Result](04_errors_option_result_and_panic.md) · [05 Traits](05_traits_and_generics.md) · [07 Layout for C](07_unsafe_and_c_interoperability.md)
- [C: fixed-point arithmetic](../../01_C/01_learning/06_fixed_point_arithmetic.md)

### Summary Section
(I write this part myself, from memory, after practising.)
