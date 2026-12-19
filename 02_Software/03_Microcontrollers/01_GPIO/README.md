# GPIO

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
Digital pins: configuring pin function and electrical properties with the Port driver, reading and writing levels with the Dio driver.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ Tutorial 5: Peripheral 1 - General purpose Input Output (GPIO) Configuration in STM32](https://youtu.be/tjDhmavBGf0)
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_PortDriver.pdf` — IO (R19-11)
  - `AUTOSAR_SWS_DIODriver.pdf` — IO (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Pin multiplexing and modes
- Port driver versus Dio driver
- Dio channels, channel groups and ports
- Pin maps per device

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Port and DIO concepts | `01_learning/01_port_and_dio_concepts.md` | planned |
| 02 | Port DIO drivers in the package | `01_learning/02_port_dio_drivers_in_the_package.md` | planned |

## In the Reference Package
- `Mcal/Port` and `Mcal/Dio`, each with code for two microcontroller families.
- Pin maps used by the generators are kept as text files next to the driver generators.
- Package pages: [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
