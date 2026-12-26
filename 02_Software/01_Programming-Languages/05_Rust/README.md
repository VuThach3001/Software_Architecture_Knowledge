# Rust

> ⬜ Optional · Zone: Software · General knowledge

## Overview
Rust for embedded systems: memory safety without a garbage collector, programs without an operating system, and safe layers over registers and interrupts.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ The Future of Programming: Rust (YouTube Playlist)](https://www.youtube.com/playlist?list=PLc7W4b0WHTAUAEAguiqpNa5H0QqXJIJI6)
  - [🎞️ Embedded Rust su ESP32 (Italian) - YouTube Playlist](https://www.youtube.com/playlist?list=PLT--ndZEB54ek5_Zv6x6WCioh5m35zh5i)
- 📝 Articles:
  - [📝 5 roadblocks to Rust adoption in embedded systems](https://www.embedded.com/5-roadblocks-to-rust-adoption-in-embedded-systems/)
  - [📝 Rust on STM32: Getting started](https://jonathanklimt.de/electronics/programming/embedded-rust/rust-on-stm32-2/)
  - [📝 From Zero to main(): Bare metal Rust](https://interrupt.memfault.com/blog/zero-to-main-rust-1)
- 🔗 Links:
  - [🔗 The Embedded Rust Book](https://docs.rust-embedded.org/book/)
  - [🔗 Community Rust support projects for STM32 microcontrollers](https://github.com/stm32-rs)
  - [🔗 Rust on ESP Community](https://github.com/esp-rs)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- One tool, Cargo, for building, testing and dependencies
- Ownership and borrowing: many readers or one writer, checked while compiling
- Enums with data and complete `match`; errors as values with `Result` and `?`
- Traits for common interfaces, with or without a table at run time
- `unsafe` in thin layers, with written reasons; C on the other side
- `no_std`: start-up, panic handler and memory map are your own task
- PACs, HALs and `embedded-hal`: registers, pin states and drivers for any chip
- Interrupts with atomics and critical sections; RTIC and embedded async

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). They are written for edition 2024 (Rust 1.85 or later); newer features are marked.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Toolchain, Cargo and crates](01_learning/01_toolchain_cargo_and_crates.md) · [practice](04_practice/01_toolchain_cargo_and_crates.toml) | `01_learning/01_toolchain_cargo_and_crates.md` | reviewed |
| 02 | [Ownership, borrowing and lifetimes](01_learning/02_ownership_borrowing_and_lifetimes.md) · [practice](04_practice/02_ownership_borrowing_and_lifetimes.toml) | `01_learning/02_ownership_borrowing_and_lifetimes.md` | reviewed |
| 03 | [Types, enums and pattern matching](01_learning/03_types_enums_and_pattern_matching.md) · [practice](04_practice/03_types_enums_and_pattern_matching.toml) | `01_learning/03_types_enums_and_pattern_matching.md` | reviewed |
| 04 | [Errors: Option, Result and panic](01_learning/04_errors_option_result_and_panic.md) · [practice](04_practice/04_errors_option_result_and_panic.toml) | `01_learning/04_errors_option_result_and_panic.md` | reviewed |
| 05 | [Traits and generics](01_learning/05_traits_and_generics.md) · [practice](04_practice/05_traits_and_generics.toml) | `01_learning/05_traits_and_generics.md` | reviewed |
| 06 | [Collections, iterators and closures](01_learning/06_collections_iterators_and_closures.md) · [practice](04_practice/06_collections_iterators_and_closures.toml) | `01_learning/06_collections_iterators_and_closures.md` | reviewed |
| 07 | [Unsafe Rust and C interoperability](01_learning/07_unsafe_and_c_interoperability.md) · [practice](04_practice/07_unsafe_and_c_interoperability.toml) | `01_learning/07_unsafe_and_c_interoperability.md` | reviewed |
| 08 | [no_std and bare-metal start-up](01_learning/08_no_std_and_bare_metal_startup.md) · [practice](04_practice/08_no_std_and_bare_metal_startup.toml) | `01_learning/08_no_std_and_bare_metal_startup.md` | reviewed |
| 09 | [Registers, PAC and HAL](01_learning/09_registers_pac_and_hal.md) · [practice](04_practice/09_registers_pac_and_hal.toml) | `01_learning/09_registers_pac_and_hal.md` | reviewed |
| 10 | [Interrupts and shared state](01_learning/10_interrupts_and_shared_state.md) · [practice](04_practice/10_interrupts_and_shared_state.toml) | `01_learning/10_interrupts_and_shared_state.md` | reviewed |
| 11 | [Embedded async](01_learning/11_embedded_async.md) · [practice](04_practice/11_embedded_async.toml) | `01_learning/11_embedded_async.md` | reviewed |

## Map
```mermaid
flowchart LR
    A["Tools, ownership<br/>01, 02"] --> B["Types and errors<br/>03, 04"]
    B --> C["Traits, iterators<br/>05, 06"]
    B --> D["Unsafe and C<br/>07"]
    C --> F["Registers and HAL<br/>09"]
    D --> E["no_std and start-up<br/>08"]
    E --> F
    F --> G["Interrupts, async<br/>10, 11"]
    classDef base fill:#e0e0e0,stroke:#666
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef gen fill:#fff3b0,stroke:#a89120
    class A,B base
    class C,D srv
    class E,F,G gen
```
*For a program on the PC, 01 to 06 are enough. For a microcontroller go on with 07 to 11.*

## In the Reference Package
No Rust is recorded there, so this topic is general knowledge. Part 2 of each note names how C, the operating system or the generators there solve the same problem.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
Self-written, small programs without external crates. Run command and expected output are in the comment at the top of the main file. All are formatted with `rustfmt` and pass Clippy with Rust 1.97.

| Note | Files | Checked |
|---|---|---|
| 01 | [Cargo.toml](02_example/01_toolchain_cargo_and_crates/Cargo.toml) · [src/lib.rs](02_example/01_toolchain_cargo_and_crates/src/lib.rs) · [src/main.rs](02_example/01_toolchain_cargo_and_crates/src/main.rs) | run, tests pass with Rust 1.100 |
| 02 | [fails.rs](02_example/02_ownership_borrowing_and_lifetimes/fails.rs) · [ownership.rs](02_example/02_ownership_borrowing_and_lifetimes/ownership.rs) | compiled and run with Rust 1.100; `fails.rs` fails as described |
| 03 | [states.rs](02_example/03_types_enums_and_pattern_matching/states.rs) | compiled and run with Rust 1.100 |
| 04 | [limits.rs](02_example/04_errors_option_result_and_panic/limits.rs) | compiled and run with Rust 1.100 |
| 05 | [sensors.rs](02_example/05_traits_and_generics/sensors.rs) | compiled and run with Rust 1.100 |
| 06 | [iterate.rs](02_example/06_collections_iterators_and_closures/iterate.rs) | compiled and run with Rust 1.100 |
| 07 | [checksum.c](02_example/07_unsafe_and_c_interoperability/checksum.c) · [ffi.rs](02_example/07_unsafe_and_c_interoperability/ffi.rs) | compiled and run with Rust 1.100 and GCC 16 |
| 08 | [.cargo/config.toml](02_example/08_no_std_and_bare_metal_startup/.cargo/config.toml) · [Cargo.toml](02_example/08_no_std_and_bare_metal_startup/Cargo.toml) · [link.x](02_example/08_no_std_and_bare_metal_startup/link.x) · [src/main.rs](02_example/08_no_std_and_bare_metal_startup/src/main.rs) | built with Rust 1.97 for `riscv32imac-unknown-none-elf`, run in QEMU 11.2 (machine `virt`), not on a chip |
| 08, Arm | [cortex_m/link.x](02_example/08_no_std_and_bare_metal_startup/cortex_m/link.x) · [cortex_m/startup.rs](02_example/08_no_std_and_bare_metal_startup/cortex_m/startup.rs) | built with Rust 1.97 for `thumbv7em-none-eabihf`, run in QEMU 11.2 (machine `mps2-an386`), not on a chip |
| 09 | [registers.rs](02_example/09_registers_pac_and_hal/registers.rs) | compiled and run with Rust 1.100 |
| 10 | [.cargo/config.toml](02_example/10_interrupts_and_shared_state/.cargo/config.toml) · [Cargo.toml](02_example/10_interrupts_and_shared_state/Cargo.toml) · [link.x](02_example/10_interrupts_and_shared_state/link.x) · [src/main.rs](02_example/10_interrupts_and_shared_state/src/main.rs) · [src/hardware.rs](02_example/10_interrupts_and_shared_state/src/hardware.rs) | built with Rust 1.97 for `riscv32imac-unknown-none-elf`, run in QEMU 11.2 (machine `virt`), not on a chip |
| 11 | [executor.rs](02_example/11_embedded_async/executor.rs) | compiled and run with Rust 1.100 |
