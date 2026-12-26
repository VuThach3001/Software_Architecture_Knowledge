# Assembly

> ⬜ Optional · Zone: Software · 🔗 Linked to the reference package

## Overview
Arm assembly as an embedded engineer needs it: the few lines that start a core, reading the disassembly of optimised C, and the
places where C is not enough: exceptions, barriers and atomic updates. The examples are for the Cortex-M4 (M profile, T32). The
reference package runs on Cortex-R52 (R profile), so each note says what is different there.

## Learning Resources
- 📘 Books:
  - [📘 Raspberry Pi Assembly Language Programming : ARM Processor Coding](https://www.amazon.com/Raspberry-Assembly-Language-Programming-Processor/dp/1484252861)
- 🎞️ Videos:
  - [🎞️ Udemy – ARM GNU Assembly Programming From Ground Up](https://www.udemy.com/course/arm-gnu-assembly-programming-from-ground-uptm/)
  - [🎞️ Assembly Language Programming with ARM – Full Tutorial for Beginners](https://www.youtube.com/watch?v=gfmRrPjnEw4)
- 📝 Articles:
  - [📝👶 Introduction to ARM Assembly Basics](https://azeria-labs.com/writing-arm-assembly-part-1/)
  - [📝 How to Use Inline Assembly Language in C Code](https://gcc.gnu.org/onlinedocs/gcc/Using-Assembly-Language-with-C.html)
- 🔗 Links:
  - [🔗 Battery info program for x86-64 Linux laptops in 298 bytes of machine code](https://github.com/meribold/btry)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- M profile and R profile: vector table, stack pointers, exception entry
- Registers, flags, T32 and A32
- Thumb-2 instruction basics: constants, addressing modes, conditions, loops
- Calling convention (AAPCS)
- Reading disassembly against the map file
- Inline assembly and intrinsics; barriers and exclusive accesses

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Reset and startup assembly](01_learning/01_reset_and_startup_assembly.md) · [practice](04_practice/01_reset_and_startup_assembly.toml) | `01_learning/01_reset_and_startup_assembly.md` | reviewed |
| 02 | [Reading disassembly and map](01_learning/02_reading_disassembly_and_map.md) · [practice](04_practice/02_reading_disassembly_and_map.toml) | `01_learning/02_reading_disassembly_and_map.md` | reviewed |
| 03 | [Registers and instruction sets](01_learning/03_registers_and_instruction_sets.md) · [practice](04_practice/03_registers_and_instruction_sets.toml) | `01_learning/03_registers_and_instruction_sets.md` | reviewed |
| 04 | [Data processing and memory access](01_learning/04_data_processing_and_memory_access.md) · [practice](04_practice/04_data_processing_and_memory_access.toml) | `01_learning/04_data_processing_and_memory_access.md` | reviewed |
| 05 | [Branches, conditions and loops](01_learning/05_branches_conditions_and_loops.md) · [practice](04_practice/05_branches_conditions_and_loops.toml) | `01_learning/05_branches_conditions_and_loops.md` | reviewed |
| 06 | [Calls, stack and AAPCS](01_learning/06_calls_stack_and_aapcs.md) · [practice](04_practice/06_calls_stack_and_aapcs.toml) | `01_learning/06_calls_stack_and_aapcs.md` | reviewed |
| 07 | [Inline assembly and intrinsics](01_learning/07_inline_assembly_and_intrinsics.md) · [practice](04_practice/07_inline_assembly_and_intrinsics.toml) | `01_learning/07_inline_assembly_and_intrinsics.md` | reviewed |
| 08 | [Exceptions, barriers and atomics](01_learning/08_exceptions_barriers_and_atomics.md) · [practice](04_practice/08_exceptions_barriers_and_atomics.toml) | `01_learning/08_exceptions_barriers_and_atomics.md` | reviewed |

## Map

```mermaid
flowchart LR
  A["03 Registers and<br/>instruction sets"] --> B["04 Data and<br/>memory access"]
  A --> C["05 Branches<br/>and loops"]
  B --> D["06 Calls, stack<br/>and AAPCS"]
  C --> D
  D --> E["02 Reading<br/>disassembly"]
  D --> F["01 Reset and<br/>startup"]
  D --> G["07 Inline assembly"]
  F --> H["08 Exceptions, barriers<br/>and atomics"]
  G --> H
  classDef base fill:#e0e0e0,stroke:#666
  classDef use fill:#e6d9ff,stroke:#7d5fb2
  class A,B,C,D base
  class E,F,G,H use
```
*A way through the notes for a beginner: first the grey language basics, then the purple uses. If you know the basics, start with 01.*

## In the Reference Package
- The code runs on Cortex-R52 cores; the compiler options select T32 ([compiler suite](../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/01_compiler_suite_and_target_options.md)).
- The build assembles the generated reset vectors ([assemble, compile, archive](../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/05_assemble_compile_archive.md)). The reset vector is placed by the linker file.
- The operating system port has its own assembler files (vectors, interrupt entry, core initialisation), which its own tool compiles ([target port layer](../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/06_target_port_layer.md)).
- Per-core entry functions in `NeoBswLib/neo_Main` are the first C code after reset ([jump table and per-core entry](../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/03_jump_table_and_per_core_entry.md)).
- A tool disassembles the functions after the build to find who reads and writes which variable ([resource model](../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/01_learning/10_resource_model.md)).
- Package pages: [NeoBswLib](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoOs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
Self-written. The build command and the expected output are at the top of each main file; run it in the folder of the example.

| # | Files | Shows | Checked |
|---|-------|-------|---------|
| 01 | [startup.s](02_example/01_reset_and_startup_assembly/startup.s) · [link.ld](02_example/01_reset_and_startup_assembly/link.ld) · [main.c](02_example/01_reset_and_startup_assembly/main.c) | Vector table, copy and zero loops, semihosting output; `build.opt` is used by all examples | run in QEMU (`mps2-an386`) |
| 02 | [heater.c](02_example/02_reading_disassembly_and_map/heater.c) · [find_symbol.py](02_example/02_reading_disassembly_and_map/find_symbol.py) | From an address to function, line and instruction | run in QEMU (`mps2-an386`); `find_symbol.py` run |
| 03 | [flags.s](02_example/03_registers_and_instruction_sets/flags.s) · [abs_diff.s](02_example/03_registers_and_instruction_sets/abs_diff.s) · [main.c](02_example/03_registers_and_instruction_sets/main.c) | The flags of five calculations; one source as T32 and as A32 | run in QEMU (`mps2-an386`); `abs_diff.s` in A32 and T32 (`mps3-an536`) |
| 04 | [access.s](02_example/04_data_processing_and_memory_access/access.s) · [main.c](02_example/04_data_processing_and_memory_access/main.c) | Addressing modes, bit-field insert, three ways to a constant | run in QEMU (`mps2-an386`) |
| 05 | [flow.s](02_example/05_branches_conditions_and_loops/flow.s) · [main.c](02_example/05_branches_conditions_and_loops/main.c) | `it` blocks, loops, `tbb` table | run in QEMU (`mps2-an386`) |
| 06 | [calls.s](02_example/06_calls_stack_and_aapcs/calls.s) · [main.c](02_example/06_calls_stack_and_aapcs/main.c) | Arguments on the stack, 64-bit values, a call back into C | run in QEMU (`mps2-an386`) |
| 07 | [inline.c](02_example/07_inline_assembly_and_intrinsics/inline.c) | Extended asm, intrinsic, built-ins, plain C | run in QEMU (`mps2-an386`) |
| 08 | [service.s](02_example/08_exceptions_barriers_and_atomics/service.s) · [main.c](02_example/08_exceptions_barriers_and_atomics/main.c) · [vectors_r52.s](02_example/08_exceptions_barriers_and_atomics/vectors_r52.s) | SVC handler, `ldrex`/`strex`, interrupt lock; Cortex-R52 vector table and IRQ entry | run in QEMU (`mps2-an386`); `vectors_r52.s` (`mps3-an536`) |

All files were built with `arm-none-eabi-gcc` 10.3 without warnings. They were run in QEMU 11.2: machine `mps2-an386` is a
Cortex-M4, `mps3-an536` a Cortex-R52. The output of the Cortex-M4 programs is the one in each head comment; the two files for the Cortex-R52 print nothing
and were called from small start files that are not part of the examples. Nothing was run on a real chip: an emulator shows results, but no timing and no reordering of memory accesses.
