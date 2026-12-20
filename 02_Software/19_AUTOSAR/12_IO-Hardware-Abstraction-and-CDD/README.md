# IO Hardware Abstraction and Complex Drivers

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
IO hardware abstraction between components and drivers, and the rules for complex drivers that bypass the layers.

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
  - `AUTOSAR_SWS_IOHardwareAbstraction.pdf` — IO (R19-11)
  - `AUTOSAR_EXP_CDDDesignAndIntegrationGuideline.pdf` — BSWGeneral (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- IO hardware abstraction
- Complex device drivers: when and how

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Io hardware abstraction | `01_learning/01_io_hardware_abstraction.md` | planned |
| 02 | Complex driver rules | `01_learning/02_complex_driver_rules.md` | planned |

## In the Reference Package
- IO hardware abstraction is replaced by IO services (`NeoIoSrv`) and device encapsulation; complex drivers include `NeoEpm`, `NeoInjVlv`, `NeoDosCpt`, `NeoESC`.
- Package pages: [NeoIoSrv](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/13_IO-Services/), [NeoEpm](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/10_Complex-Drivers/), [NeoInjVlv](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/10_Complex-Drivers/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
