# Diagnostic Stack

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Diagnostics in AUTOSAR: the communication manager Dcm, the event manager Dem, function inhibition FiM and the default error tracer Det.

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
  - `AUTOSAR_SWS_DiagnosticCommunicationManager.pdf` — Diagnostics (R19-11)
  - `AUTOSAR_SWS_DiagnosticEventManager.pdf` — Diagnostics (R19-11)
  - `AUTOSAR_SWS_FunctionInhibitionManager.pdf` — SystemServices (R19-11)
  - `AUTOSAR_SWS_DefaultErrorTracer.pdf` — SystemServices (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Diagnostic stack overview
- Dcm: sessions, security, services
- Dem: events, debouncing, DTCs, freeze frames
- FiM: inhibition
- Det: development errors

## Map
```mermaid
flowchart TB
  A["01 · Overview<br/>Who detects, remembers, reacts?"] --> B["02 · DCM<br/>What does the tester want?"]
  A --> C["03 · DEM<br/>Is it a real fault?"]
  A --> E["05 · Det<br/>Who used a module wrongly?"]
  C --> D["04 · FIM<br/>May the function still run?"]
  B <-->|"read and clear faults"| C
  classDef svc fill:#e6d9ff,color:#302448
  class A,B,C,D,E svc
```
*Read 03 and 04 together, because every permission starts with an event. Det is a separate path for software mistakes.*

## Notes
Each note has seven practice items in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Diagnostic stack overview](01_learning/01_diagnostic_stack_overview.md) · [practice](04_practice/01_diagnostic_stack_overview.toml) | `01_learning/01_diagnostic_stack_overview.md` | reviewed |
| 02 | [DCM](01_learning/02_dcm.md) · [practice](04_practice/02_dcm.toml) | `01_learning/02_dcm.md` | reviewed |
| 03 | [DEM](01_learning/03_dem.md) · [practice](04_practice/03_dem.toml) | `01_learning/03_dem.md` | reviewed |
| 04 | [FIM](01_learning/04_fim.md) · [practice](04_practice/04_fim.toml) | `01_learning/04_fim.md` | reviewed |
| 05 | [Default error tracer](01_learning/05_default_error_tracer.md) · [practice](04_practice/05_default_error_tracer.toml) | `01_learning/05_default_error_tracer.md` | reviewed |

## In the Reference Package
- `NeoComDia` (Dcm), `NeoDSMBas` (fault manager with Dem/FiM adapter and Det), `NeoDiaBas` (OBD services).
- Package pages: [NeoComDia](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoDSMBas](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoDiaBas](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
