# Measurement and Calibration

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Measurement and calibration in AUTOSAR: the XCP module, calibration parameters in components and A2L generation from descriptions.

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
  - `AUTOSAR_SWS_XCP.pdf` — Communication (R19-11)
  - `AUTOSAR_TR_AIMeasurementCalibrationDiagnostics.pdf` — ApplicationInterfaces (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- XCP module
- Calibration parameters and memory
- A2L generation

## Map
```mermaid
flowchart LR
  A["03 · A2L generation<br/>What is at which address?"] --> T["Calibration tool"]
  T <-->|"read, write, sample"| X["01 · XCP module<br/>How does the tool get in?"]
  X -->|"changed value"| P["02 · Parameters<br/>Who owns the value?"]
  P -->|"description"| A
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  class P app
  class X svc
```
*Start with note 01. Notes 02 and 03 explain what the tool changes and how it finds it.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Notes 01 and 03 have
seven practice items, note 02 has eight.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [XCP module](01_learning/01_xcp_module.md) · [practice](04_practice/01_xcp_module.toml) | `01_learning/01_xcp_module.md` | reviewed |
| 02 | [Calibration parameters in components](01_learning/02_calibration_parameters_in_components.md) · [practice](04_practice/02_calibration_parameters_in_components.toml) | `01_learning/02_calibration_parameters_in_components.md` | reviewed |
| 03 | [A2L generation from descriptions](01_learning/03_a2l_generation_from_descriptions.md) · [practice](04_practice/03_a2l_generation_from_descriptions.toml) | `01_learning/03_a2l_generation_from_descriptions.md` | reviewed |

## In the Reference Package
- `NeoComPtc/Xcp`, `NeoCalSup`, and the A2L steps of the post-build (`07_Post-Build`).
- Package pages: [NeoComPtc](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoCalSup](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
