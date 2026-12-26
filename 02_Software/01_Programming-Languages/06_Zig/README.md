# Zig

> ⬜ Optional · Zone: Software · General knowledge

## Overview
Zig as an alternative to C: explicit memory, errors in the types, code that runs at compile time, and a C cross-compiler in the same tool. The language has no version 1.0 yet, so this is a topic for learning, prototypes and PC tools.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
  - [📝 Testing Zig for embedded development](https://www.kuon.ch/post/2022-06-22-zig-embed/)
  - [📝 Zig Bare Metal Programming on STM32F103 — Booting up](https://maldus512.medium.com/zig-bare-metal-programming-on-stm32f103-booting-up-b0ecdcf0de35)
- 🔗 Links:
  - [🔗 Zig Embedded Group](https://github.com/ZigEmbeddedGroup)
  - [🔗 MicroZig - Unified abstraction layer and HAL for several microcontrollers](https://github.com/ZigEmbeddedGroup/microzig)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- One tool for building, testing, formatting and dependencies; the build file is a Zig program
- Optionals and error unions: the type says what can go wrong
- Slices that know their length, and allocators passed as parameters
- `comptime` instead of macros and templates
- C without a layer in between, and `zig cc` as a cross-compiler
- Registers as `packed struct`, own start-up code, and MicroZig

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). They are written for Zig 0.17.1 and MicroZig 0.17.46. Other versions need changes, because each Zig release breaks some code.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Toolchain and build system](01_learning/01_toolchain_and_build_system.md) · [practice](04_practice/01_toolchain_and_build_system.toml) | `01_learning/01_toolchain_and_build_system.md` | reviewed |
| 02 | [Types, errors and optionals](01_learning/02_types_errors_and_optionals.md) · [practice](04_practice/02_types_errors_and_optionals.toml) | `01_learning/02_types_errors_and_optionals.md` | reviewed |
| 03 | [Pointers, slices and allocators](01_learning/03_pointers_slices_and_allocators.md) · [practice](04_practice/03_pointers_slices_and_allocators.toml) | `01_learning/03_pointers_slices_and_allocators.md` | reviewed |
| 04 | [comptime](01_learning/04_comptime.md) · [practice](04_practice/04_comptime.toml) | `01_learning/04_comptime.md` | reviewed |
| 05 | [C interoperability and cross-compiling](01_learning/05_c_interoperability_and_cross_compiling.md) · [practice](04_practice/05_c_interoperability_and_cross_compiling.toml) | `01_learning/05_c_interoperability_and_cross_compiling.md` | reviewed |
| 06 | [Bare metal and MicroZig](01_learning/06_bare_metal_and_microzig.md) · [practice](04_practice/06_bare_metal_and_microzig.toml) | `01_learning/06_bare_metal_and_microzig.md` | reviewed |

## Map
```mermaid
flowchart LR
    A["Toolchain, build<br/>01"] --> B["Types, errors, optionals<br/>02"]
    B --> C["Pointers, allocators<br/>03"]
    C --> D["comptime<br/>04"]
    C --> E["C and cross-compiling<br/>05"]
    D --> F["Bare metal, MicroZig<br/>06"]
    E --> F
    classDef base fill:#e0e0e0,stroke:#666
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef gen fill:#fff3b0,stroke:#a89120
    class A,B,C base
    class D,E srv
    class F gen
```
*Only interested in `zig cc` for a C project? Then 01 and 05 are enough.*

## In the Reference Package
No Zig is recorded there, so this topic is general knowledge. Part 2 of each note names how C, the operating system or the generators there solve the same problem.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
Self-written, small programs. Run command and expected output are in the comment at the top of the main file. All are formatted with `zig fmt`.

| Note | Files | Checked |
|---|---|---|
| 01 | [build.zig](02_example/01_toolchain_and_build_system/build.zig) · [build.zig.zon](02_example/01_toolchain_and_build_system/build.zig.zon) · [src/main.zig](02_example/01_toolchain_and_build_system/src/main.zig) · [src/crc8.zig](02_example/01_toolchain_and_build_system/src/crc8.zig) | built and run with Zig 0.17.1, tests pass |
| 02 | [sensor.zig](02_example/02_types_errors_and_optionals/sensor.zig) | compiled and run with Zig 0.17.1 |
| 03 | [record.zig](02_example/03_pointers_slices_and_allocators/record.zig) | compiled and run with Zig 0.17.1, tests pass |
| 04 | [tables.zig](02_example/04_comptime/tables.zig) | compiled and run with Zig 0.17.1, tests pass |
| 05 | [build.zig](02_example/05_c_interoperability_and_cross_compiling/build.zig) · [src/main.zig](02_example/05_c_interoperability_and_cross_compiling/src/main.zig) · [src/filter.c](02_example/05_c_interoperability_and_cross_compiling/src/filter.c) · [src/filter.h](02_example/05_c_interoperability_and_cross_compiling/src/filter.h) | built and run with Zig 0.17.1; also built for Linux on arm and aarch64, not started there |
| 06 | [build.zig](02_example/06_bare_metal_and_microzig/build.zig) · [link.ld](02_example/06_bare_metal_and_microzig/link.ld) · [src/main.zig](02_example/06_bare_metal_and_microzig/src/main.zig) · [src/registers.zig](02_example/06_bare_metal_and_microzig/src/registers.zig) | built with Zig 0.17.1, tests pass on the PC, run in QEMU; not run on the board |
