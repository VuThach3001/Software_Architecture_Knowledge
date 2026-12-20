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
- NeoDnoxCtl — Coordinates NOx reduction: SCR dosing demand and NOx targets.
- NeoEGSPM — Heater and power management of exhaust-gas sensors (to verify).
- NeoEGSPrepn — Prepares exhaust-gas sensor signals for the application (to verify).
- NeoEGTaDet — Detects manipulation of the after-treatment system (to verify).
- NeoExhMgT — Requests heating measures to reach and keep after-treatment temperatures.
- NeoExhMod — Models temperatures and flows along the exhaust line.
- NeoIndcMngt — Driver warnings and performance limits required when the SCR system is not working.
- NeoNSC — Loading, regeneration and diagnosis of a NOx storage catalyst.
- NeoOxiCat — Monitoring and models of the diesel oxidation catalyst.
- NeoPFlt — Soot loading, regeneration control and diagnosis of the particulate filter.
- NeoSCRCat — Models and monitoring of the SCR catalyst (ammonia storage, efficiency).
- NeoSCRCtl — Controls urea dosing into the SCR catalyst.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoDnoxCtl | `01_learning/01_NeoDnoxCtl.md` | planned |
| 02 | NeoEGSPM | `01_learning/02_NeoEGSPM.md` | planned |
| 03 | NeoEGSPrepn | `01_learning/03_NeoEGSPrepn.md` | planned |
| 04 | NeoEGTaDet | `01_learning/04_NeoEGTaDet.md` | planned |
| 05 | NeoExhMgT | `01_learning/05_NeoExhMgT.md` | planned |
| 06 | NeoExhMod | `01_learning/06_NeoExhMod.md` | planned |
| 07 | NeoIndcMngt | `01_learning/07_NeoIndcMngt.md` | planned |
| 08 | NeoNSC | `01_learning/08_NeoNSC.md` | planned |
| 09 | NeoOxiCat | `01_learning/09_NeoOxiCat.md` | planned |
| 10 | NeoPFlt | `01_learning/10_NeoPFlt.md` | planned |
| 11 | NeoSCRCat | `01_learning/11_NeoSCRCat.md` | planned |
| 12 | NeoSCRCtl | `01_learning/12_NeoSCRCtl.md` | planned |

## In the Reference Package
- Layer: application.
- `NeoDnoxCtl`: 74 module folders; 1 arxml, 70 c, 23 h, 250 xml.
- `NeoEGSPM`: 25 module folders; 1 arxml, 24 c, 101 xml.
- `NeoEGSPrepn`: 12 module folders; 11 c, 1 h, 63 xml.
- `NeoEGTaDet`: 2 module folders; 1 c, 1 h, 5 xml.
- `NeoExhMgT`: 13 module folders; 8 c, 32 h, 40 xml.
- `NeoExhMod`: 16 module folders; 12 c, 28 h, 60 xml.
- `NeoIndcMngt`: 3 module folders; 2 c, 8 xml.
- `NeoNSC`: 3 module folders; 1 c, 5 h, 5 xml.
- `NeoOxiCat`: 5 module folders; 3 c, 7 h, 12 xml.
- `NeoPFlt`: 10 module folders; 6 c, 19 h, 28 xml.
- `NeoSCRCat`: 5 module folders; 4 c, 4 h, 13 xml.
- `NeoSCRCtl`: 7 module folders; 6 c, 3 h, 20 xml.
- Package pages: [NeoDnoxCtl](./), [NeoEGSPM](./), [NeoEGSPrepn](./), [NeoEGTaDet](./), [NeoExhMgT](./), [NeoExhMod](./), [NeoIndcMngt](./), [NeoNSC](./), [NeoOxiCat](./), [NeoPFlt](./), [NeoSCRCat](./), [NeoSCRCtl](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
