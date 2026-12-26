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

## Map
```mermaid
flowchart TB
  Q{"Can the MCAL drivers<br/>serve the hardware?"}
  Q -->|"yes"| A["01 · IO hardware abstraction<br/>one port per ECU signal"]
  Q -->|"no, special timing<br/>or functions"| B["02 · Complex driver<br/>direct hardware access"]
  A --> M["MCAL drivers"]
  B --> H["Microcontroller hardware"]
  M --> H
  classDef ask fill:#e0e0e0,color:#222222
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef mcal fill:#ffd6d6,color:#512321
  class Q ask
  class A ecu
  class B cdd
  class M,H mcal
```
*Two ways from the application to the hardware. The normal way uses the MCAL. The complex driver is the exception that needs a reason.*

## Notes
Each note has seven practice items in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [IO hardware abstraction](01_learning/01_io_hardware_abstraction.md) · [practice](04_practice/01_io_hardware_abstraction.toml) | `01_learning/01_io_hardware_abstraction.md` | reviewed |
| 02 | [Complex driver rules](01_learning/02_complex_driver_rules.md) · [practice](04_practice/02_complex_driver_rules.toml) | `01_learning/02_complex_driver_rules.md` | reviewed |

## In the Reference Package
- IO hardware abstraction is replaced by IO services (`NeoIoSrv`) and device encapsulation; complex drivers include `NeoEpm`, `NeoInjVlv`, `NeoDosCpt`, `NeoESC`.
- Package pages: [NeoIoSrv](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/13_IO-Services/), [NeoEpm](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/10_Complex-Drivers/), [NeoInjVlv](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/10_Complex-Drivers/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
