# SPI

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
SPI as the main link between the microcontroller and external IO, power-stage and sensor chips; jobs, sequences and channels in AUTOSAR.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️👶 Understanding SPI](https://www.youtube.com/watch?v=0nVNwozXsIc)
  - [🎞️ SPI: The serial peripheral interface](https://www.youtube.com/watch?v=MCi7dCBhVpQ)
  - [🎞️ Getting Started with STM32 and Nucleo Part 5: How to Use SPI | Digi-Key Electronics](https://www.youtube.com/watch?v=eFKeNPJq50g)
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_SPIHandlerDriver.pdf` — Communication (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Clock polarity and phase
- Chip selects
- AUTOSAR channels, jobs, sequences
- Synchronous and asynchronous transfers

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | SPI sequences jobs channels | `01_learning/01_spi_sequences_jobs_channels.md` | planned |
| 02 | SPI to external chips | `01_learning/02_spi_to_external_chips.md` | planned |

## In the Reference Package
- `Mcal/Spi`; external power-stage and supervisor chips are driven over SPI from `NeoIoExtDev`.
- Package pages: [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/), [NeoIoExtDev](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/13_IO-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
