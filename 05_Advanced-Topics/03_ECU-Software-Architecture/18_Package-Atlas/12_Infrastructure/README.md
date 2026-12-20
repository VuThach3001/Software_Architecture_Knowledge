# Infrastructure

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Infrastructure cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoBootCtrl — Boot control blocks that tell the boot stage which software is valid and where it starts.
- NeoBswLib — Platform services: per-core main entry, memory layout, reset handling, platform service functions.
- NeoCalSup — Calibration emulation, overlay RAM, bypass and calibration wake-up.
- NeoCB — Common base definitions and generators shared by many packages (to verify).
- NeoCel — Base types, compiler abstraction and MemMap templates used by every package (to verify).
- NeoPartnMgr — Data exchange and state handling between OS partitions.
- NeoSecuMgr — HSM driver, secure boot, secure debug, feature activation and software update.
- NeoSftyHw — Hardware safety tests, MPU context wrapper, program-flow checks, shut-off paths and the external watchdog.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoBootCtrl | `01_learning/01_NeoBootCtrl.md` | planned |
| 02 | NeoBswLib | `01_learning/02_NeoBswLib.md` | planned |
| 03 | NeoCalSup | `01_learning/03_NeoCalSup.md` | planned |
| 04 | NeoCB | `01_learning/04_NeoCB.md` | planned |
| 05 | NeoCel | `01_learning/05_NeoCel.md` | planned |
| 06 | NeoPartnMgr | `01_learning/06_NeoPartnMgr.md` | planned |
| 07 | NeoSecuMgr | `01_learning/07_NeoSecuMgr.md` | planned |
| 08 | NeoSftyHw | `01_learning/08_NeoSftyHw.md` | planned |

## In the Reference Package
- Layer: services.
- `NeoBootCtrl`: 2 module folders; 3 arxml, 44 java, 5 tpl.
- `NeoBswLib`: 8 module folders; 18 arxml, 32 c, 54 h, 80 java, 41 tpl.
- `NeoCalSup`: 12 module folders; 30 arxml, 134 c, 59 h, 94 java, 44 tpl, 1 xml.
- `NeoCB`: 7 module folders; 6 arxml, 6 c, 31 h, 3 java, 4 tpl, 7 xml.
- `NeoCel`: 11 module folders; 17 arxml, 2 h, 18 tpl.
- `NeoPartnMgr`: 1 module folders; 1 c, 1 h.
- `NeoSecuMgr`: 13 module folders; 5 arxml, 65 c, 167 h, 1 xml.
- `NeoSftyHw`: 31 module folders; 68 arxml, 54 c, 62 h, 46 java, 58 tpl.
- Package pages: [NeoBootCtrl](./), [NeoBswLib](./), [NeoCalSup](./), [NeoCB](./), [NeoCel](./), [NeoPartnMgr](./), [NeoSecuMgr](./), [NeoSftyHw](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
