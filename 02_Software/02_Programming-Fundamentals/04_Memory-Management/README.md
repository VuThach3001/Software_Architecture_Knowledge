# Memory Management

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package

## Overview
No heap: every object is static, placed by memory sections into RAM classes that the startup code initialises, with a stack per task and core and regions protected by the MPU.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ Understanding the C runtime memory model](https://www.youtube.com/watch?v=3F3lp_F2YpQ)
  - [🎞️ Pointers and dynamic memory - stack vs heap](https://www.youtube.com/watch?v=_8-ht2AKyH4)
  - [🎞️ Dynamic Memory Allocation | C Programming Tutorial](https://www.youtube.com/watch?v=R0qIYWo8igs)
  - [🎞️ Dynamic memory allocation in C - malloc calloc realloc free](https://www.youtube.com/watch?v=xDVC3wKjS64&t=140s)
- 📝 Articles:
  - [📝 What is Memory Leak in C/C++? How can we avoid?](https://aticleworld.com/what-is-memory-leak-in-c-c-how-can-we-avoid/)
  - [📝 Understanding Memory Management in Rust](https://medium.com/geekculture/understanding-memory-management-in-rust-a341cfce9807)
  - [📝 Memory Management in Python](https://realpython.com/python-memory-management/)
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_MemoryMapping.pdf` — Memory (R19-11)
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Static allocation only
- Init classes: zero-initialised, copy-initialised, not initialised, reset-safe
- Memory sections and MemMap
- Stacks per task and per core
- MPU regions per OS application

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Static allocation only | `01_learning/01_static_allocation_only.md` | planned |
| 02 | Sections init classes and startup copy | `01_learning/02_sections_init_classes_and_startup_copy.md` | planned |
| 03 | Stack per task and core | `01_learning/03_stack_per_task_and_core.md` | planned |
| 04 | Memory protection regions | `01_learning/04_memory_protection_regions.md` | planned |

## In the Reference Package
- Output section names encode OS application, core and init class; the linker file is generated from the memory-layout inventory (`neo_MemLay`).
- RAM is initialised per core by `neo_Main` using `neo_MemLay` tables.
- `NeoSftyHw` wraps initialisation calls in an MPU context so each runs with the right access rights.
- Package pages: [NeoBswLib](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoCel](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoSftyHw](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoOs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
