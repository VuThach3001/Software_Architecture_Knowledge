# SRAM / DRAM

> 🟧 Recommended · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
RAM types and the RAM classes of an ECU: zero-initialised, initialised, not initialised and reset-safe.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ What is SRAM?](https://www.youtube.com/watch?v=kU2SsUUsftA)
  - [🎞️ SDRAM Hardware & Firmware Tutorial (STM32) - Phil's Lab #80](https://www.youtube.com/watch?v=h28D4AaPSjg)
  - [🎞️ SDRAM in STM32 || MT48LC4](https://www.youtube.com/watch?v=QnDenqvzwyE)
- 📝 Articles:
  - [📝 SRAM vs DRAM: Difference Between SRAM & DRAM Explained](https://www.enterprisestorageforum.com/hardware/sram-vs-dram/)
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- SRAM basics
- RAM classes
- Reset-safe RAM
- ECC on RAM

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | RAM classes and reset safe RAM | `01_learning/01_ram_classes_and_reset_safe_ram.md` | planned |

## In the Reference Package
- Init classes are visible in output section names; RAM init is done by `neo_Main` with `neo_MemLay` tables.
- Package pages: [NeoBswLib](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
