# Memory Stack

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Non-volatile data: NvM, the memory abstraction interface, flash EEPROM emulation and the flash driver.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ AUTOSAR Basics | AUTOSAR Tutorial | Architecture | Automotive](https://www.youtube.com/watch?v=7b5BY1IAfwY)
  - [🎞️ Introduction to AUTOSAR](https://www.youtube.com/watch?v=NfZI8wvgZPo)
  - [🎞️ Udemy - Autosar Architecture (Learn from Scratch with Demo)](https://www.udemy.com/course/autosar-architecture/)
- 📝 Articles:
  - [📝 OSEK OS Overview](https://www.autosartoday.com/posts/osek_os_overview)
- 🔗 Links:
  - [🔗 AUTOSAR Standards](https://www.autosar.org/standards)
  - [💎 🔗 OSEK/VDX Operating System Specification 2.2.3](https://www.osek-vdx.org/mirror/os223.pdf)
  - [💎 🔗 OSEK/VDX OIL (OSEK Implementation Language) Specification 2.4.1](https://www.osek-vdx.org/mirror/oil241.pdf)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_NVRAMManager.pdf` — Memory (R19-11)
  - `AUTOSAR_SWS_MemoryAbstractionInterface.pdf` — Memory (R19-11)
  - `AUTOSAR_SWS_FlashEEPROMEmulation.pdf` — Memory (R19-11)
  - `AUTOSAR_SWS_FlashDriver.pdf` — Memory (R19-11)
  - `AUTOSAR_EXP_NVDataHandling.pdf` — Memory (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Memory stack overview
- NVRAM manager: blocks, jobs, ReadAll/WriteAll
- Memory abstraction interface
- Flash EEPROM emulation
- Flash driver

## Map
```mermaid
flowchart TB
  A["01 · Memory stack overview"] --> B["02 · NvM<br/>Which block should be saved?"]
  B --> C["03 · MemIf<br/>Which device handles it?"]
  C --> D["04 · Fee<br/>Which record holds the data?"]
  D --> E["05 · Fls<br/>Which flash range is accessed?"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class B svc
  class C,D ecu
  class E mcal
```
*Follow the eight-byte shutdown block down to flash. At the next startup, work back up the stack to explain where the saved value ends up.*

## Notes
Each note has seven practice items in `04_practice/`, except note 03 with six.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Memory stack overview](01_learning/01_memory_stack_overview.md) · [practice](04_practice/01_memory_stack_overview.toml) | `01_learning/01_memory_stack_overview.md` | reviewed |
| 02 | [NVRAM manager](01_learning/02_nvram_manager.md) · [practice](04_practice/02_nvram_manager.toml) | `01_learning/02_nvram_manager.md` | reviewed |
| 03 | [Memory abstraction interface](01_learning/03_memory_abstraction_interface.md) · [practice](04_practice/03_memory_abstraction_interface.toml) | `01_learning/03_memory_abstraction_interface.md` | reviewed |
| 04 | [Flash EEPROM emulation](01_learning/04_flash_eeprom_emulation.md) · [practice](04_practice/04_flash_eeprom_emulation.toml) | `01_learning/04_flash_eeprom_emulation.md` | reviewed |
| 05 | [Flash driver](01_learning/05_flash_driver.md) · [practice](04_practice/05_flash_driver.toml) | `01_learning/05_flash_driver.md` | reviewed |

## In the Reference Package
- `Mem` (NvM, MemIf, `neo_FeeFs*`, `neo_Fls*`).
- Package pages: [Mem](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/14_Memory-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
