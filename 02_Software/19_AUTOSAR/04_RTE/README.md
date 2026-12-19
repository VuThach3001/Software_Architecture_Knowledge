# RTE

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The runtime environment that implements the virtual functional bus on one ECU: its API, communication semantics, task mapping, the BSW scheduler and multicore.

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
  - `AUTOSAR_SWS_RTE.pdf` — RTE (R19-11)
  - `AUTOSAR_SRS_RTE.pdf` — RTE (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Contract and generation phases
- RTE API
- Implicit and explicit communication
- Mapping runnables to tasks
- BSW scheduler (SchM)
- Multicore RTE and IOC
- RTE implementation plugins
- Measurement and calibration support

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | RTE role and generation phases | `01_learning/01_rte_role_and_generation_phases.md` | planned |
| 02 | RTE api | `01_learning/02_rte_api.md` | planned |
| 03 | Implicit and explicit communication | `01_learning/03_implicit_and_explicit_communication.md` | planned |
| 04 | Task mapping of runnables | `01_learning/04_task_mapping_of_runnables.md` | planned |
| 05 | BSW scheduler | `01_learning/05_bsw_scheduler.md` | planned |
| 06 | Multicore RTE and IOC | `01_learning/06_multicore_rte_and_ioc.md` | planned |
| 07 | RTE implementation plugins | `01_learning/07_rte_implementation_plugins.md` | planned |
| 08 | Measurement and calibration support | `01_learning/08_measurement_and_calibration_support.md` | planned |

## In the Reference Package
- A commercial RTE generator produces `Rte.c`, one C file per OS task and about 2,700 headers; see `10_RTE-and-Legacy-Processes`.
- Package pages: [Rte](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/16_RTE/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
