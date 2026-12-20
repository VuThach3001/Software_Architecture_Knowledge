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
- NeoESC — Runs functions synchronously to crank angle: angle-based tasks and events derived from engine position (to verify).
- NeoHESrv — Services shared by engine functions, such as common states and helpers (to verify).
- NeoMo — Function and controller monitoring of the three-level safety concept: checks torque and other safety-relevant paths independently.
- NeoSIA — Immobiliser handshake and access control to engine start.
- NeoSysVar — Software switches that select function variants of the application at build or calibration time.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoESC | `01_learning/01_NeoESC.md` | planned |
| 02 | NeoHESrv | `01_learning/02_NeoHESrv.md` | planned |
| 03 | NeoMo | `01_learning/03_NeoMo.md` | planned |
| 04 | NeoSIA | `01_learning/04_NeoSIA.md` | planned |
| 05 | NeoSysVar | `01_learning/05_NeoSysVar.md` | planned |

## In the Reference Package
- Layer: application.
- `NeoESC`: 3 module folders; 13 arxml, 2 c, 4 h, 1 java.
- `NeoHESrv`: 4 module folders; 2 c, 7 h, 8 xml.
- `NeoMo`: 65 module folders; 22 arxml, 205 c, 53 h, 27 java, 8 tpl, 129 xml.
- `NeoSIA`: 7 module folders; 5 arxml, 8 c, 16 h, 13 xml.
- `NeoSysVar`: 3 module folders; 3 c, 8 h, 4 xml.
- Package pages: [NeoESC](./), [NeoHESrv](./), [NeoMo](./), [NeoSIA](./), [NeoSysVar](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
