# NOR / NAND

> 🟧 Recommended · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
NOR flash behaviour that shapes ECU software: sectors, erase and program, endurance, read-while-write and ECC.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ QSPI in STM32 || Write and Read || N25Q](https://www.youtube.com/watch?v=xIfh_uYy-OU)
  - [🎞️ QSPI in STM32 || Boot from EXT Memory || XIP || N25Q](https://www.youtube.com/watch?v=gAyuF20ok8c)
  - [🎞️ Flash Memory in Embedded Linux Systems](https://www.youtube.com/watch?v=hdwMvwJIV-Y)
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_FlashDriver.pdf` — Memory (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Sectors and erase granularity
- Program and erase times
- Endurance and retention
- ECC

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Nor flash program erase endurance | `01_learning/01_nor_flash_program_erase_endurance.md` | planned |

## In the Reference Package
- Flash drivers per device in `Mem` (`rba_Fls<Device>`), with memory ECC handling and memory diagnosis.
- Package pages: [Mem](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/14_Memory-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
