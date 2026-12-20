# DMA

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
Moving data without loading the CPU: DMA channels that feed converter results or serial buffers.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ Introduction to Direct Memory Access (DMA)](https://www.youtube.com/watch?v=M16l_ymlfcs)
  - [🎞️ STM32 DMA PT 1](https://www.youtube.com/watch?v=yvLHtXJ_KSg)
  - [🎞️ STM32 DMA PT 2](https://www.youtube.com/watch?v=Kb8dX18xYuo)
  - [🎞️ Getting Started With STM32 & Nucleo Part 4: Working with ADC and DMA - Maker.io](https://www.youtube.com/watch?v=EsZLgqhqfO0)
  - [🎞️ STM32 UART DMA and IDLE LINE || Receive unknown length DATA](https://www.youtube.com/watch?v=Bo6MC5A8uTE)
- 📝 Articles:
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Channels, transfers and triggers
- Linked descriptors
- Cache coherence
- DMA and memory protection

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | DMA basics | `01_learning/01_dma_basics.md` | planned |
| 02 | DMA driver in the package | `01_learning/02_dma_driver_in_the_package.md` | planned |

## In the Reference Package
- `neo_Dma` in `Mcal`, initialised early in the driver init list.
- Package pages: [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
