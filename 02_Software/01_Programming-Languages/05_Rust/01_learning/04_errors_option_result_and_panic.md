---
id: rust-n-04-errors-option-result-and-panic
title: "Errors: Option, Result and panic"
kind: concept
packages: [NeoDSMBas]
sources:
  ref:
    - { title: "The Rust Programming Language", section: "Error Handling", url: "https://doc.rust-lang.org/book/ch09-00-error-handling.html" }
    - { title: "Rust standard library", section: "Module core::result; Module core::option; Macro panic: When to use panic! vs Result", url: "https://doc.rust-lang.org/core/result/" }
    - { title: "The Rust Reference", section: "The try propagation expression; Panic", url: "https://doc.rust-lang.org/reference/" }
    - { title: "The Cargo Book", section: "Profiles: panic", url: "https://doc.rust-lang.org/cargo/reference/profiles.html" }
    - { title: "The Embedded Rust Book", section: "Panicking", url: "https://docs.rust-embedded.org/book/start/panicking.html" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det_ReportError] }
status: reviewed
---

# Cornell Notes

## Topic: Errors: Option, Result and panic

### Cue Column
- When do you return `Option`, when `Result`, and when do you panic?
- What does `?` do, step by step?
- How does an error of a library become an error of your own type?
- When is `unwrap` acceptable?
- What is the difference between "unwind" and "abort"?
- Which normal-looking expressions can panic?
- What must happen after a panic in an ECU?

### Notes Section

#### 1. Essence

```mermaid
flowchart TD
    A["Something did not work"] --> B{"Can the caller<br/>do something about it?"}
    B -->|"yes, and 'nothing there' is normal"| O["Option&lt;T&gt;"]
    B -->|"yes, and the reason matters"| R["Result&lt;T, E&gt;"]
    B -->|"no, the program itself is wrong"| P["panic!"]
```
*Errors are normal return values. A panic is for bugs, not for bad input.*

`Result<T, E>` is an enum: `Ok(value)` or `Err(error)`. To reach the value you must look at both cases. If you ignore a `Result` completely, the compiler warns; write `let _ = …` if you mean it.

**Handing an error on: `?`**

```rust
fn parse_line(line: &str) -> Result<u32, LimitError> {
    let (_, text) = line.split_once('=').ok_or(LimitError::NoSeparator)?;
    let value = text.trim().parse()?;
    Ok(value)
}
```

`expr?` means: for `Ok(v)` go on with `v`; for `Err(e)` return at once with `Err(From::from(e))`. The conversion with `From` lets errors of different libraries flow into one type:

```rust
enum LimitError {
    NoSeparator,
    NotANumber(std::num::ParseIntError),
}

impl From<std::num::ParseIntError> for LimitError {
    fn from(cause: std::num::ParseIntError) -> Self {
        Self::NotANumber(cause)
    }
}
```

![The function parse_line with a good and a bad line: Ok(85) goes on to the last line, a ParseIntError is converted and leaves the function at the question mark](assets/04_errors_option_result_and_panic-question-mark.svg)
*The good way runs down through the function, the bad way leaves it at the first question mark that sees an error.*

`?` works for `Option` too, but the two do not mix: `ok_or(…)` makes a `Result` of an `Option`, `.ok()` goes the other way.

**Your own error type**

- An enum with one variant per case that the caller may treat differently.
- `Display` for the text a person reads, `Debug` for the developer, `std::error::Error` so that it fits into other libraries.
- In a small tool `Box<dyn std::error::Error>` as error type is enough: `?` accepts every error. It needs a heap, and the caller can hardly tell cases apart.

`main` may return a `Result`; an `Err` is printed with `Debug`, and the exit code is 1.

**Useful methods**

| Method | Meaning |
|---|---|
| `unwrap_or(100)`, `unwrap_or_default()` | A replacement value |
| `map(f)`, `map_err(f)` | Change only the value, or only the error |
| `and_then(f)` | Next step, which can fail too |
| `unwrap()`, `expect("why")` | The value, or a panic |

`expect` is better than `unwrap`: its text says why this cannot fail. Both are fine in tests and first drafts. In code for a product each one needs a reason.

**Panic.** These panic without the word appearing in the source: an index out of range, division by zero, overflow in a debug build, `RefCell` borrowed twice. The alternatives are `get(i)`, `checked_div`, `checked_add` and `try_borrow`.

| `panic =` in the profile | What happens |
|---|---|
| `"unwind"` (usual on a PC) | The stack is cleaned up, `Drop` runs, only this thread ends |
| `"abort"` | The program ends at once; smaller code |

`std::panic::catch_unwind` can stop an unwinding panic at a border, for example between plug-ins. It is not a replacement for exceptions, and it does nothing with `"abort"`.

**On a microcontroller** there is no operating system that ends the program and starts it again. The program defines one function with `#[panic_handler]` that never returns ([note 08](08_no_std_and_bare_metal_startup.md)). What it does is a decision about safety: bring the outputs to a safe state,
save the place and the reason, and reset. A handler that only loops for ever relies on the watchdog. The text of the messages also costs flash.

#### 2. In the Reference Package
AUTOSAR functions return a `Std_ReturnType`: `E_OK`, `E_NOT_OK` or a small number of the module ([Standard types](../../../19_AUTOSAR/05_BSW-General/01_learning/02_standard_and_platform_types.md)). Results come back through pointers, and
nothing in C forces the caller to look at the return value.

Programming errors go to `Det_ReportError`. It calls the configured hooks and records the report. Whether the program then stops is a decision of the project ([Development and production errors](../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md)). A processor exception
is nearer to a panic: the state is saved, then the core is reset ([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)). No Rust is recorded there.

#### 3. Worked Example
[limits.rs](../02_example/04_errors_option_result_and_panic/limits.rs) reads lines such as `temp = 85`:

```text
ok: 85
line 1: no '=' found
line 2: 'abc' is not a number: invalid digit found in string
line 1: 300 is above 150
default: 100
panic caught: true
```

1. *Layers:* `parse_line` knows only its line. `parse_file` adds the line number with `map_err`. Each layer adds what only it knows.
2. *Type of the number:* `parse()` has no type in the source. The compiler takes `u32`, because the function returns it.
3. *Empty file:* `Ok(None)` is no error here, and `main` uses 100.
4. *Panic:* the index is one too large. The program ends in a controlled way; C would read whatever is behind the array.

#### 4. Elsewhere

| Language | Errors | Forgotten check |
|---|---|---|
| C | Return code, `errno` | Silent |
| C++ | Exceptions, `std::expected` (C++23) | Exception ends the program |
| Go | Second result `err` | Silent for the compiler |
| Python | Exceptions | Exception ends the program |
| Rust | `Result` | Warning; without the check no value |

**Related**
- [03 Enums](03_types_enums_and_pattern_matching.md) · [05 Traits: From, Display](05_traits_and_generics.md) · [08 Panic handler](08_no_std_and_bare_metal_startup.md)
- [C: assert](../../01_C/01_learning/28_assert_and_stdlib.md)

### Summary Section
(I write this part myself, from memory, after practising.)
