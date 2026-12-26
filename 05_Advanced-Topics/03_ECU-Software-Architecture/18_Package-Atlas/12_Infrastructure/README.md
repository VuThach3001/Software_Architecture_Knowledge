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
- NeoBootCtrl — Generators and device templates that build the first software stage, boot control, from the project's settings.
- NeoBswLib — Platform services: per-core main entry, memory layout, reset and exception handling, trap log, locks, memory functions and FIFO.
- NeoCalSup — Calibration emulation with overlay RAM, measurement tables, bypass and calibration wake-up.
- NeoCB — Application side of the customer boot block: description of the flash blocks, build check and hand-over of programming data.
- NeoCel — Templates for base types, compiler abstraction and MemMap headers, the EcuC module and shared description elements.
- NeoPartnMgr — Queues for data exchange between tasks, cores and separately built programs.
- NeoSecuMgr — HSM driver, secure boot, secure debug, feature activation and software update.
- NeoSftyHw — Hardware safety tests, error handling, program-flow checks, shut-off paths, MPU context wrapper and the external watchdog.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoBootCtrl — builds the first software stage of the ECU](01_learning/01_NeoBootCtrl.md) · [practice](04_practice/01_NeoBootCtrl.toml) | `01_learning/01_NeoBootCtrl.md` | reviewed |
| 02 | [NeoBswLib — platform services from core entry to reset](01_learning/02_NeoBswLib.md) · [practice](04_practice/02_NeoBswLib.toml) | `01_learning/02_NeoBswLib.md` | reviewed |
| 03 | [NeoCalSup — calibration support behind the tool access](01_learning/03_NeoCalSup.md) · [practice](04_practice/03_NeoCalSup.toml) | `01_learning/03_NeoCalSup.md` | reviewed |
| 04 | [NeoCB — application side of the customer boot block](01_learning/04_NeoCB.md) · [practice](04_practice/04_NeoCB.toml) | `01_learning/04_NeoCB.md` | reviewed |
| 05 | [NeoCel — base types, compiler abstraction and memory mapping](01_learning/05_NeoCel.md) · [practice](04_practice/05_NeoCel.toml) | `01_learning/05_NeoCel.md` | reviewed |
| 06 | [NeoPartnMgr — queues between tasks, cores and programs](01_learning/06_NeoPartnMgr.md) · [practice](04_practice/06_NeoPartnMgr.toml) | `01_learning/06_NeoPartnMgr.md` | reviewed |
| 07 | [NeoSecuMgr — platform side of the ECU security](01_learning/07_NeoSecuMgr.md) · [practice](04_practice/07_NeoSecuMgr.toml) | `01_learning/07_NeoSecuMgr.md` | reviewed |
| 08 | [NeoSftyHw — safety mechanisms close to the hardware](01_learning/08_NeoSftyHw.md) · [practice](04_practice/08_NeoSftyHw.toml) | `01_learning/08_NeoSftyHw.md` | reviewed |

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
- Package pages: [NeoBootCtrl](01_learning/01_NeoBootCtrl.md), [NeoBswLib](01_learning/02_NeoBswLib.md), [NeoCalSup](01_learning/03_NeoCalSup.md), [NeoCB](01_learning/04_NeoCB.md), [NeoCel](01_learning/05_NeoCel.md), [NeoPartnMgr](01_learning/06_NeoPartnMgr.md), [NeoSecuMgr](01_learning/07_NeoSecuMgr.md), [NeoSftyHw](01_learning/08_NeoSftyHw.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
