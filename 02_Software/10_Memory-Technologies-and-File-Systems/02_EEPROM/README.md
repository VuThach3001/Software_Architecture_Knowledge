# EEPROM

> 🟧 Recommended · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
EEPROM and its emulation on data flash.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ Using EEPROM with Arduino - Internal & External](https://www.youtube.com/watch?v=ShqvATqXA7g)
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_FlashEEPROMEmulation.pdf` — Memory (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- EEPROM versus flash
- Emulation by copying blocks
- Wear levelling

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Eeprom emulation on flash | `01_learning/01_eeprom_emulation_on_flash.md` | planned |

## In the Reference Package
- `Mem/rba_FeeFs*` emulates EEPROM on data flash below `NvM`.
- Package pages: [Mem](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/14_Memory-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
