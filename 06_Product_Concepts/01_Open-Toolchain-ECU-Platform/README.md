# Open-Toolchain ECU Platform

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Applying this architecture with alternative tools: what is tool-independent, and how the compiler, OS, RTE, BSW configuration and calibration chain map to open or other commercial tools. Holds `Concept.md` and `Learning_Tracker.md` in the NeoLearning product format.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
  - [Sources for the tool statements](03_resources/links.md): every public tool named in the notes, with licence, state and the date it was checked
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_RTE.pdf` — RTE (R19-11)
  - `AUTOSAR_SWS_OS.pdf` — System services (R19-11)
  - `AUTOSAR_SWS_MemoryMapping.pdf` — BSW general (R19-11)
  - `AUTOSAR_TPS_ECUConfiguration.pdf` — Methodology and templates (R19-11)

## Key Concepts
- Tool-independent essence
- Compiler and linker port
- OS alternatives
- RTE alternatives
- BSW configuration alternatives
- Calibration toolchain alternatives
- Minimal skeleton

## Map
```mermaid
flowchart TB
  A["01 · What stays,<br/>what is replaced?"] --> B["02 · Compiler and linker"]
  A --> C["03 · OS"]
  A --> D["04 · RTE"]
  A --> E["05 · BSW configuration"]
  A --> F["06 · Calibration chain"]
  B --> G["07 · Minimal skeleton<br/>all layers, one component"]
  C --> G
  D --> G
  E --> G
  F --> G
  classDef app fill:#cfe8ff,color:#102a43
  classDef rte fill:#ffe4b3,color:#4a3000
  classDef svc fill:#e6d9ff,color:#302448
  classDef os fill:#e0e0e0,color:#222222
  classDef mcal fill:#ffd6d6,color:#512321
  class A,G app
  class B mcal
  class C os
  class D rte
  class E,F svc
```
*Read note 01 first. Notes 02 to 06 each replace one tool and can be read in any order. Note 07 puts the pieces together in a program that runs on a PC.*

## Notes
Each note has seven or eight practice items in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [What is tool independent](01_learning/01_what_is_tool_independent.md) · [practice](04_practice/01_what_is_tool_independent.toml) | `01_learning/01_what_is_tool_independent.md` | reviewed |
| 02 | [Compiler and linker port](01_learning/02_compiler_and_linker_port.md) · [practice](04_practice/02_compiler_and_linker_port.toml) | `01_learning/02_compiler_and_linker_port.md` | reviewed |
| 03 | [OS alternatives](01_learning/03_os_alternatives.md) · [practice](04_practice/03_os_alternatives.toml) | `01_learning/03_os_alternatives.md` | reviewed |
| 04 | [RTE alternatives](01_learning/04_rte_alternatives.md) · [practice](04_practice/04_rte_alternatives.toml) | `01_learning/04_rte_alternatives.md` | reviewed |
| 05 | [BSW configuration alternatives](01_learning/05_bsw_configuration_alternatives.md) · [practice](04_practice/05_bsw_configuration_alternatives.toml) | `01_learning/05_bsw_configuration_alternatives.md` | reviewed |
| 06 | [Calibration toolchain alternatives](01_learning/06_calibration_toolchain_alternatives.md) · [practice](04_practice/06_calibration_toolchain_alternatives.toml) | `01_learning/06_calibration_toolchain_alternatives.md` | reviewed |
| 07 | [Minimal skeleton](01_learning/07_minimal_skeleton.md) · [practice](04_practice/07_minimal_skeleton.toml) | `01_learning/07_minimal_skeleton.md` | reviewed |

## In the Reference Package
- Each note starts from a unit of [ECU Software Architecture](../../05_Advanced-Topics/03_ECU-Software-Architecture/README.md) and replaces its tools.
- The tools of the package itself are listed in [Tool Inventory](../../05_Advanced-Topics/03_ECU-Software-Architecture/16_Tool-Inventory/README.md).

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../docs/FORMAT.md).

## Code Examples
- [Minimal skeleton](02_example/minimal_skeleton/README.md): one component, three tasks, a hand-written RTE and a small generator. It was compiled and run on a PC, not on an Arm target.
