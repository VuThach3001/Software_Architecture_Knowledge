# Clock Management

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
The clock tree, PLLs and the Mcu driver that sets them at startup.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ STM32: Change clock speed via registers](https://www.youtube.com/watch?v=W_9jPMgiqaQ)
  - [🎞️ #1. Intro to STM32F4 Register Based Programming || Clock Setup || LED Blinking || NO HAL](https://www.youtube.com/watch?v=GJ_LFAlOlSk)
  - [🎞️ Tutorial 8: MCU Clocks configuration in STM32 using STM32CUBEMX](https://www.youtube.com/watch?v=y8yNsWpQiTM)
  - [🎞️ Clock sources and PLL in ARM Cortex M4](https://www.youtube.com/watch?v=2ou8FQ_7PdI)
- 📝 Articles:
  - [📝 Clock Configuration in STM32](https://medium.com/@csrohit/clock-configuration-in-stm32-6a058da220e0)
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_MCUDriver.pdf` — MCAL (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Oscillators and PLLs
- Clock tree and dividers
- Clock monitoring
- Mcu driver clock initialisation

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Clock tree and PLL | `01_learning/01_clock_tree_and_pll.md` | planned |
| 02 | MCU driver clock init | `01_learning/02_mcu_driver_clock_init.md` | planned |

## In the Reference Package
- `Mcal/Mcu`, called from the EcuM driver init list.
- Package pages: [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/), [NeoESM](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
