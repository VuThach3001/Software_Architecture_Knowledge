# Assembly

> ⬜ Optional · Zone: Software · 🔗 Linked to the reference package

## Overview
The few lines of assembly that start a core, and reading disassembly when debugging optimised C.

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
- Reset vector and startup code
- Thumb-2 instruction basics
- Calling convention (AAPCS)
- Reading disassembly against the map file

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Reset and startup assembly | `01_learning/01_reset_and_startup_assembly.md` | planned |
| 02 | Reading disassembly and map | `01_learning/02_reading_disassembly_and_map.md` | planned |

## In the Reference Package
- Assembler sources (`.s`) are assembled in the compile stage; the reset vector is placed at the start of flash by the linker file.
- Per-core entry functions in `NeoBswLib/neo_Main` are the first C code after reset.
- The build exports a disassembly for timing analysis.
- Package pages: [NeoBswLib](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoOs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
