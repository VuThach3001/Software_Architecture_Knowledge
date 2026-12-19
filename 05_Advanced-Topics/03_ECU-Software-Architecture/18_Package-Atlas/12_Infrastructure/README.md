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
- BootCtrl — Boot control blocks that tell the boot stage which software is valid and where it starts.
- BswLib — Platform services: per-core main entry, memory layout, reset handling, platform service functions.
- CalSup — Calibration emulation, overlay RAM, bypass and calibration wake-up.
- CB — Common base definitions and generators shared by many packages (to verify).
- CUCEL — Base types, compiler abstraction and MemMap templates used by every package (to verify).
- PartnMgr — Data exchange and state handling between OS partitions.
- SecuMgr — HSM driver, secure boot, secure debug, feature activation and software update.
- SftyHw — Hardware safety tests, MPU context wrapper, program-flow checks, shut-off paths and the external watchdog.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | BootCtrl | `01_learning/01_BootCtrl.md` | planned |
| 02 | BswLib | `01_learning/02_BswLib.md` | planned |
| 03 | CalSup | `01_learning/03_CalSup.md` | planned |
| 04 | CB | `01_learning/04_CB.md` | planned |
| 05 | CUCEL | `01_learning/05_CUCEL.md` | planned |
| 06 | PartnMgr | `01_learning/06_PartnMgr.md` | planned |
| 07 | SecuMgr | `01_learning/07_SecuMgr.md` | planned |
| 08 | SftyHw | `01_learning/08_SftyHw.md` | planned |

## In the Reference Package
- Layer: services.
- `BootCtrl`: 2 module folders; 3 arxml, 44 java, 5 tpl.
- `BswLib`: 8 module folders; 18 arxml, 32 c, 54 h, 80 java, 41 tpl.
- `CalSup`: 12 module folders; 30 arxml, 134 c, 59 h, 94 java, 44 tpl, 1 xml.
- `CB`: 7 module folders; 6 arxml, 6 c, 31 h, 3 java, 4 tpl, 7 xml.
- `CUCEL`: 11 module folders; 17 arxml, 2 h, 18 tpl.
- `PartnMgr`: 1 module folders; 1 c, 1 h.
- `SecuMgr`: 13 module folders; 5 arxml, 65 c, 167 h, 1 xml.
- `SftyHw`: 31 module folders; 68 arxml, 54 c, 62 h, 46 java, 58 tpl.
- Package pages: [BootCtrl](./), [BswLib](./), [CalSup](./), [CB](./), [CUCEL](./), [PartnMgr](./), [SecuMgr](./), [SftyHw](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
