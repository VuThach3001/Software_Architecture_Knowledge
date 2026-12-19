# Exhaust System

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Exhaust System cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- DnoxCtl — Coordinates NOx reduction: SCR dosing demand and NOx targets.
- EGSPM — Heater and power management of exhaust-gas sensors (to verify).
- EGSPrepn — Prepares exhaust-gas sensor signals for the application (to verify).
- EGTaDet — Detects manipulation of the after-treatment system (to verify).
- ExhMgT — Requests heating measures to reach and keep after-treatment temperatures.
- ExhMod — Models temperatures and flows along the exhaust line.
- IndcMngt — Driver warnings and performance limits required when the SCR system is not working.
- NSC — Loading, regeneration and diagnosis of a NOx storage catalyst.
- OxiCat — Monitoring and models of the diesel oxidation catalyst.
- PFlt — Soot loading, regeneration control and diagnosis of the particulate filter.
- SCRCat — Models and monitoring of the SCR catalyst (ammonia storage, efficiency).
- SCRCtl — Controls urea dosing into the SCR catalyst.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | DnoxCtl | `01_learning/01_DnoxCtl.md` | planned |
| 02 | EGSPM | `01_learning/02_EGSPM.md` | planned |
| 03 | EGSPrepn | `01_learning/03_EGSPrepn.md` | planned |
| 04 | EGTaDet | `01_learning/04_EGTaDet.md` | planned |
| 05 | ExhMgT | `01_learning/05_ExhMgT.md` | planned |
| 06 | ExhMod | `01_learning/06_ExhMod.md` | planned |
| 07 | IndcMngt | `01_learning/07_IndcMngt.md` | planned |
| 08 | NSC | `01_learning/08_NSC.md` | planned |
| 09 | OxiCat | `01_learning/09_OxiCat.md` | planned |
| 10 | PFlt | `01_learning/10_PFlt.md` | planned |
| 11 | SCRCat | `01_learning/11_SCRCat.md` | planned |
| 12 | SCRCtl | `01_learning/12_SCRCtl.md` | planned |

## In the Reference Package
- Layer: application.
- `DnoxCtl`: 74 module folders; 1 arxml, 70 c, 23 h, 250 xml.
- `EGSPM`: 25 module folders; 1 arxml, 24 c, 101 xml.
- `EGSPrepn`: 12 module folders; 11 c, 1 h, 63 xml.
- `EGTaDet`: 2 module folders; 1 c, 1 h, 5 xml.
- `ExhMgT`: 13 module folders; 8 c, 32 h, 40 xml.
- `ExhMod`: 16 module folders; 12 c, 28 h, 60 xml.
- `IndcMngt`: 3 module folders; 2 c, 8 xml.
- `NSC`: 3 module folders; 1 c, 5 h, 5 xml.
- `OxiCat`: 5 module folders; 3 c, 7 h, 12 xml.
- `PFlt`: 10 module folders; 6 c, 19 h, 28 xml.
- `SCRCat`: 5 module folders; 4 c, 4 h, 13 xml.
- `SCRCtl`: 7 module folders; 6 c, 3 h, 20 xml.
- Package pages: [DnoxCtl](./), [EGSPM](./), [EGSPrepn](./), [EGTaDet](./), [ExhMgT](./), [ExhMod](./), [IndcMngt](./), [NSC](./), [OxiCat](./), [PFlt](./), [SCRCat](./), [SCRCtl](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
