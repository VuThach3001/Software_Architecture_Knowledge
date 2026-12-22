# Timing and Multicore

> 🟧 Recommended · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Timing descriptions and multicore: timing extensions, OS applications and partitions, distributing BSW over cores.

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
  - `AUTOSAR_TPS_TimingExtensions.pdf` — MethodologyAndTemplates (R19-11)
  - `AUTOSAR_EXP_BSWDistributionGuide.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Timing extensions
- OS applications and partitions
- BSW distribution on multicore
- Timing extensions: events, event chains and constraints in five timing views (VFB, SW-C, system, BSW, ECU)
- Reaction versus age latency; net versus gross execution time; Logical Execution Time for implicit communication
- An OS-Application implements one partition and is bound to one core; tasks never migrate, each core schedules on its own
- Counters, alarms and schedule tables stay on one core; resources protect within a core, spinlocks across cores; data crosses through the IOC
- BSW across partitions: functional clusters, master/satellite modules talking through `SchM_Send` over the IOC, MCAL multicore types I–V
- One BswM per BSW partition, one EcuM per core

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Timing extensions](01_learning/01_timing_extensions.md) · [practice](04_practice/01_timing_extensions.toml) | `01_learning/01_timing_extensions.md` | draft |
| 02 | [OS applications and partitions](01_learning/02_os_applications_and_partitions.md) · [practice](04_practice/02_os_applications_and_partitions.toml) | `01_learning/02_os_applications_and_partitions.md` | reviewed |
| 03 | [BSW distribution on multicore](01_learning/03_bsw_distribution_on_multicore.md) · [practice](04_practice/03_bsw_distribution_on_multicore.toml) | `01_learning/03_bsw_distribution_on_multicore.md` | draft |

## Map
```mermaid
flowchart LR
    N1["Timing extensions"] --> N2["OS applications and partitions"]
    N2 --> N3["BSW distribution on multicore"]
    N1 -.->|"latency across cores"| N3
    classDef sys fill:#ffe4b3,stroke:#333
    classDef os fill:#e0e0e0,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class N1 sys
    class N2 os
    class N3 svc
```
*Read left to right: what timing requirements say, how the OS splits the ECU into partitions on cores, and how the basic software is spread over them.*

## In the Reference Package
- Six cores, twelve OS applications; see `14_Multicore-and-Variants` in the ECU architecture.
- Timing extensions are used only for execution order: 137 `*_EOC.arxml` files (46 in packages, 91 generated into `_neoout`) hold 495 execution-order constraints and no latency, age or execution-time constraint.
- Six cores, SC3, 12 OS-Applications (two per core, all trusted) implementing 12 non-restartable partitions; no OS spinlocks are configured, and the 31 IOC communications are requested by the RTE generator.
- One BswM main function (core 2), an EcuM main function on every core, Com main functions split per bus over cores 2 and 5; BSW exclusive areas use the `neo_BswSrv` library locks instead of OS spinlocks.
- Package pages: [NeoOs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
