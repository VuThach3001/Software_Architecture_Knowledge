# Watchdog Stack

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Supervision of program execution: watchdog manager supervision types and the watchdog interface.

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
  - `AUTOSAR_SWS_WatchdogManager.pdf` — Safety (R19-11)
  - `AUTOSAR_SWS_WatchdogInterface.pdf` — Safety (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Alive, deadline and logical supervision
- Supervised entities and checkpoints
- Watchdog interface and driver

## Map
```mermaid
flowchart TB
  A["01 · WdgM<br/>Is the software still healthy?"] --> B["02 · WdgIf<br/>Which watchdog is meant?"]
  B --> C["Wdg driver<br/>When is the hardware serviced?"]
  C --> D["Hardware watchdog<br/>Has the time run out?"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class A svc
  class B ecu
  class C,D mcal
```
*Each layer answers one question. The hardware resets the controller when the answers from above stop coming.*

## Notes
Each note has seven practice items in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Watchdog manager supervision types](01_learning/01_watchdog_manager_supervision_types.md) · [practice](04_practice/01_watchdog_manager_supervision_types.toml) | `01_learning/01_watchdog_manager_supervision_types.md` | reviewed |
| 02 | [Watchdog interface](01_learning/02_watchdog_interface.md) · [practice](04_practice/02_watchdog_interface.toml) | `01_learning/02_watchdog_interface.md` | reviewed |

## In the Reference Package
- `NeoWdgS` (WdgM, WdgIf), `NeoWdgSApl`, `Mcal/Wdg`.
- Package pages: [NeoWdgS](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoWdgSApl](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
