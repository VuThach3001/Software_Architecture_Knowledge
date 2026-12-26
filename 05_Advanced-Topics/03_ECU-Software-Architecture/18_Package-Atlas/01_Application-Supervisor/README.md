# Application Supervisor

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Application Supervisor cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoESC — Starts the engine-synchronous tasks for the events of the engine position package and gives the application tasks their sample time.
- NeoHESrv — Helpers for engines with several cylinder banks or two control units: functions that combine bank or cylinder values, and macros that build bank-specific names.
- NeoMo — Function monitoring, level 2 of the three-level safety concept: checks torque and other safety-relevant paths with its own calculation.
- NeoSIA — Immobiliser part of the engine control unit, and access protection for memory ranges.
- NeoSysVar — Software switches: small values that functions read at run time, from the data set or from non-volatile memory, to select a variant.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoESC — engine-synchronous tasks and the sample time](01_learning/01_NeoESC.md) · [practice](04_practice/01_NeoESC.toml) | `01_learning/01_NeoESC.md` | reviewed |
| 02 | [NeoHESrv — helpers for engines with several banks](01_learning/02_NeoHESrv.md) · [practice](04_practice/02_NeoHESrv.toml) | `01_learning/02_NeoHESrv.md` | reviewed |
| 03 | [NeoMo — function monitoring, level 2 of the safety concept](01_learning/03_NeoMo.md) · [practice](04_practice/03_NeoMo.toml) | `01_learning/03_NeoMo.md` | reviewed |
| 04 | [NeoSIA — immobiliser and access protection](01_learning/04_NeoSIA.md) · [practice](04_practice/04_NeoSIA.toml) | `01_learning/04_NeoSIA.md` | reviewed |
| 05 | [NeoSysVar — software switches at run time](01_learning/05_NeoSysVar.md) · [practice](04_practice/05_NeoSysVar.toml) | `01_learning/05_NeoSysVar.md` | reviewed |

## In the Reference Package
- Layer: application.
- `NeoESC`: 3 module folders; 13 arxml, 2 c, 4 h, 1 java.
- `NeoHESrv`: 4 module folders; 2 c, 7 h, 8 xml.
- `NeoMo`: 65 module folders; 22 arxml, 205 c, 53 h, 27 java, 8 tpl, 129 xml.
- `NeoSIA`: 7 module folders; 5 arxml, 8 c, 16 h, 13 xml.
- `NeoSysVar`: 3 module folders; 3 c, 8 h, 4 xml.
- Package pages: [NeoESC](01_learning/01_NeoESC.md), [NeoHESrv](01_learning/02_NeoHESrv.md), [NeoMo](01_learning/03_NeoMo.md), [NeoSIA](01_learning/04_NeoSIA.md), [NeoSysVar](01_learning/05_NeoSysVar.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
