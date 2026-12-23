---
id: rust-n-08-no-std-and-bare-metal-startup
title: "no_std and bare-metal start-up"
kind: concept
packages: [NeoBswLib, NeoConf]
sources:
  ref:
    - { title: "The Embedded Rust Book", section: "A no_std Rust Environment; Panicking; Collections; Optimizations: the speed size tradeoff", url: "https://docs.rust-embedded.org/book/" }
    - { title: "The Embedonomicon", section: "The smallest #![no_std] program; Memory layout; Why don't we initialize .data and .bss using Rust", url: "https://docs.rust-embedded.org/embedonomicon/" }
    - { title: "The Rust Reference", section: "Panic: The panic_handler attribute", url: "https://doc.rust-lang.org/reference/panic.html" }
    - { title: "The rustc book", section: "Platform Support; Codegen Options", url: "https://doc.rust-lang.org/rustc/platform-support.html" }
    - { title: "Crate cortex-m-rt 0.7", section: "Requirements; Attribute macros", url: "https://docs.rs/cortex-m-rt/" }
    - { title: "Crate riscv-rt 0.18", section: "Requirements; Features", url: "https://docs.rs/riscv-rt/" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_MemLay/neo_MemLay_RamInit.h" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_Main/neo_Main_Cfg_<Device>.c", symbols: [neo_Main_JumpTable_cau32] }
status: draft
---

# Cornell Notes

## Topic: no_std and bare-metal start-up

### Cue Column
- What is in `core`, in `alloc` and in `std`?
- What do `#![no_std]` and `#![no_main]` say?
- Which two things must a bare-metal program bring along?
- What has to happen between reset and the first line of Rust, and why not in Rust?
- What do `cortex-m-rt` and `riscv-rt` take off your hands?
- Which target name belongs to which processor?
- What makes the program small?

### Notes Section

#### 1. Essence

```mermaid
flowchart TD
    R["Reset"] --> S["Assembly: stack pointer"]
    S --> D["copy .data from flash to RAM"]
    D --> B["fill .bss with zero"]
    B --> M["Rust: main, type fn() -> !"]
    M --> L["endless loop, interrupts"]
    M -.->|"panic"| P["#[panic_handler]<br/>safe state, reset"]
```
*Rust assumes that every `static` already has its value. So the steps before it are assembly.*

**Three layers of the library**

| Crate | Contains | Needs |
|---|---|---|
| `core` | Numbers, slices, `Option`, iterators, formatting, atomics, `ptr` | Nothing |
| `alloc` | `Box`, `Vec`, `String`, `Arc`, `BTreeMap` | A global allocator |
| `std` | All of this, and files, threads, network, `HashMap` | An operating system |

`#![no_std]` at the top of a crate means: use only `core`. Many libraries are written this way and work on the PC and on the chip. With `extern crate alloc;` and a `#[global_allocator]` the middle layer is added. Most small systems do without it.

**What a bare-metal program must bring**

1. *An entry point.* There is nobody who calls `main`, therefore `#![no_main]` and a symbol that the linker script or the vector table names. It returns `!`, that is, never.
2. *A panic handler,* exactly one in the whole program:

```rust
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    // outputs to a safe state, save info.location(), then reset
    loop {
        core::hint::spin_loop();
    }
}
```

Set `panic = "abort"` in the profiles.

**Why assembly for `.data` and `.bss`?** A Rust program that writes over its own `static` variables before they are valid breaks the rules of the language: the pointer to the first symbol may not be used for the whole section, and the variables would exist before they are initialised. In assembly these rules do not apply. The memory map comes from a linker script, as in C
([linker scripts](../../../05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md)).

**Normally a crate does it.** `cortex-m-rt` and `riscv-rt` contain the start-up code, the linker script and the vector table. You provide a `memory.x` with the addresses of flash and RAM, and mark your function:

```rust
#[cortex_m_rt::entry]
fn main() -> ! {
    loop {}
}
```

The macro checks the signature. *(This snippet needs the crate and was not compiled.)*

**Targets**

| Target | Processor |
|---|---|
| `thumbv6m-none-eabi` | Cortex-M0, M0+: no compare-and-swap |
| `thumbv7em-none-eabihf` | Cortex-M4F, M7F |
| `armv8r-none-eabihf`, `thumbv8r-none-eabihf` | Armv8-R, for example Cortex-R52 |
| `riscv32imac-unknown-none-elf` | 32-bit RISC-V with multiply, atomics, short instructions |

`none` means "no operating system", `hf` "floating-point values in FPU registers". These are tier 2 targets: the Rust project guarantees that they build, not that all tests run.

**Size**

- Always build with `--release`. `opt-level = "s"` or `"z"`, `lto = true` and `codegen-units = 1` help further.
- Debug information stays in the ELF file and costs no flash. So `debug = true` is fine in a release build.
- Text formatting is expensive. The panic messages use it too.
- Generics make one copy per type ([note 05](05_traits_and_generics.md)).

**Testing.** Keep the logic in a library crate with `#![no_std]` and test it on the PC. Only the thin rest needs an emulator or a board.

#### 2. In the Reference Package
The same work is done there in C and generated tables, and with more cases:

- There is no generic copy loop. `neo_MemLay` generates tables of areas to clear and to copy, per core and per class. The type of the reset decides which classes are touched
  ([RAM initialisation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/04_ram_initialisation.md)). A `static` in Rust knows only "initialised" and "zero"; data that must survive a reset needs its own section
  and `MaybeUninit`.
- There is no `main` either. Each core starts in its own function from a jump table
  ([Jump table and per-core entry](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/03_jump_table_and_per_core_entry.md)).
- The cores are Cortex-R52, for which Rust has the targets named above. No Rust is recorded there.

#### 3. Worked Example
[startup](../02_example/08_no_std_and_bare_metal_startup/src/main.rs) has no dependencies and runs in QEMU (machine `virt`, RISC-V). The first MiB of its memory plays the flash:

```text
hello from no_std
.data 42, .bss 0
after change: 43 and 1
panic at line 110: index out of bounds: the len is 3 but the index is 3
```

1. `_start` sets the stack pointer, copies `.data`, clears `.bss` and calls `rust_main`.
2. The variable with the value 42 has two addresses: 0x8000_1120 in the "flash" and 0x8010_0000 in RAM (release build). Without the copy loop the program would read what happens to be in RAM.
3. The UART is two addresses with volatile access. `impl Write for Uart` gives it `writeln!`.
4. The wrong index is found at run time. The handler prints the place, and QEMU ends with exit code 1.

The release build needs about 4.3 KiB of flash.

The same start-up for an Arm Cortex-M4F is in [cortex_m/startup.rs](../02_example/08_no_std_and_bare_metal_startup/cortex_m/startup.rs) (target `thumbv7em-none-eabihf`, QEMU machine `mps2-an386`). There the core itself reads the stack pointer and the start address from the vector table. The code must switch on the FPU before the first floating-point instruction, because a target with `hf` uses its registers.

#### 4. Elsewhere

| Language | Without an operating system |
|---|---|
| C | Start-up code of the compiler or chip maker ([C: stack and heap](../../01_C/01_learning/11_stack_heap_and_lifetime.md)) |
| C++ | The same, plus constructors of global objects before `main` |
| Zig | No separate library layer; the standard library is used as far as it fits |
| Go | Only with TinyGo |

**Related**
- [01 Targets with rustup](01_toolchain_cargo_and_crates.md) · [04 Panic](04_errors_option_result_and_panic.md) · [09 Registers](09_registers_pac_and_hal.md) · [10 Interrupts](10_interrupts_and_shared_state.md)

### Summary Section
(I write this part myself, from memory, after practising.)
