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
  - `AUTOSAR_EXP_VFB.pdf` — VFB and ECU deployment (R19-11)
  - `AUTOSAR_TPS_SoftwareComponentTemplate.pdf` — runnable behavior and access (R19-11)
  - `AUTOSAR_SWS_BSWGeneral.pdf` — basic software interfaces (R19-11)
  - `AUTOSAR_SWS_OS.pdf` — IOC communication (R19-11)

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

## Map
```mermaid
flowchart TB
  A["01 · RTE role and generation phases"] --> B["02 · RTE API"]
  A --> D["04 · Task mapping of runnables"]
  B --> C["03 · Implicit and explicit communication"]
  D --> E["05 · BSW scheduler"]
  D --> F["06 · Multicore RTE and IOC"]
  C --> F
  C --> G["07 · RTE implementation plugins"]
  B --> H["08 · Measurement and calibration support"]
  classDef rte fill:#ffe4b3
  classDef svc fill:#e6d9ff
  classDef os fill:#e0e0e0
  class A,B,C,D,G,H rte
  class E svc
  class F os
```
*Start with generation. Follow an API to see when data becomes visible, or follow an event to see which task runs the code.*

## Notes
Each note has three exercises and three flashcards in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [RTE role and generation phases](01_learning/01_rte_role_and_generation_phases.md) · [practice](04_practice/01_rte_role_and_generation_phases.toml) | `01_learning/01_rte_role_and_generation_phases.md` | reviewed |
| 02 | [RTE API](01_learning/02_rte_api.md) · [practice](04_practice/02_rte_api.toml) | `01_learning/02_rte_api.md` | reviewed |
| 03 | [Implicit and explicit communication](01_learning/03_implicit_and_explicit_communication.md) · [practice](04_practice/03_implicit_and_explicit_communication.toml) | `01_learning/03_implicit_and_explicit_communication.md` | reviewed |
| 04 | [Task mapping of runnables](01_learning/04_task_mapping_of_runnables.md) · [practice](04_practice/04_task_mapping_of_runnables.toml) | `01_learning/04_task_mapping_of_runnables.md` | reviewed |
| 05 | [BSW scheduler](01_learning/05_bsw_scheduler.md) · [practice](04_practice/05_bsw_scheduler.toml) | `01_learning/05_bsw_scheduler.md` | reviewed |
| 06 | [Multicore RTE and IOC](01_learning/06_multicore_rte_and_ioc.md) · [practice](04_practice/06_multicore_rte_and_ioc.toml) | `01_learning/06_multicore_rte_and_ioc.md` | reviewed |
| 07 | [RTE implementation plugins](01_learning/07_rte_implementation_plugins.md) · [practice](04_practice/07_rte_implementation_plugins.toml) | `01_learning/07_rte_implementation_plugins.md` | reviewed |
| 08 | [Measurement and calibration support](01_learning/08_measurement_and_calibration_support.md) · [practice](04_practice/08_measurement_and_calibration_support.toml) | `01_learning/08_measurement_and_calibration_support.md` | reviewed |

## In the Reference Package
- The RTE generator produces `Rte.c`, one source file per task and 2,685 headers in the RTE file groups. For the task bodies, message transfers and scheduler headers, see [RTE and legacy processes](../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/README.md).
- Package pages: [Rte](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/16_RTE/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
