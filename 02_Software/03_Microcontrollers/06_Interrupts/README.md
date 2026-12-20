# Interrupts

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
Interrupt controller, priorities and nesting, and the AUTOSAR OS split into category 1 and category 2 interrupts.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ Polling/Interrupt/DMA differences explained easily](https://www.youtube.com/watch?v=LNPBr3WvuNg)
  - [🎞️ Level Up Your Arduino Code: External Interrupts](https://www.youtube.com/watch?v=J61_PKyWjxU)
  - [🎞️ Tutorial 10: Peripheral 2 - Nested Vector Interrupt controller (NVIC) in STM32](https://www.youtube.com/watch?v=qwebM-YaSU4)
  - [🎞️ Tutorial 11: LAB - External Interrupt ( EXTI ) Interfacing in STM32 using STM32CUBEMX](https://www.youtube.com/watch?v=oJc0seuBbzI)
  - [🎞️ Tutorial 12: Interrupt Priorities in STM32](https://www.youtube.com/watch?v=aXLJD4qJmtk)
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11)
  - `AUTOSAR_EXP_InterruptHandlingExplanation.pdf` — BSWGeneral (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Vector table and priorities
- Nesting and latency
- Category 1 versus category 2 ISRs
- Interrupt configuration in the OS

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Interrupt controller and priorities | `01_learning/01_interrupt_controller_and_priorities.md` | planned |
| 02 | Category 1 and 2 interrupts | `01_learning/02_category_1_and_2_interrupts.md` | planned |
| 03 | Interrupt configuration in the package | `01_learning/03_interrupt_configuration_in_the_package.md` | planned |

## In the Reference Package
- About 80 ISRs are defined in the OS configuration (`NeoConf/NeoOs/Os`); the interrupt configuration header is generated with the OS.
- Package pages: [NeoOs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
