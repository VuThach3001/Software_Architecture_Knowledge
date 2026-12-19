# Engine and Torque

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Engine and Torque cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- CoEng — Coordinates engine operating states and modes.
- EngDem — Collects engine demands and limits (to verify).
- EngM — Engine mechanics: friction, speed and related quantities (to verify).
- EngStrt — Start and stop coordination of the engine.
- EngTmr — Engine running times and timers.
- SysCo — System observer and coordinator of system-level states (to verify).
- TCE — Coordinates torque requests along the torque path.
- TME — Torque model of the engine: conversion between torque and injection quantity.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | CoEng | `01_learning/01_CoEng.md` | planned |
| 02 | EngDem | `01_learning/02_EngDem.md` | planned |
| 03 | EngM | `01_learning/03_EngM.md` | planned |
| 04 | EngStrt | `01_learning/04_EngStrt.md` | planned |
| 05 | EngTmr | `01_learning/05_EngTmr.md` | planned |
| 06 | SysCo | `01_learning/06_SysCo.md` | planned |
| 07 | TCE | `01_learning/07_TCE.md` | planned |
| 08 | TME | `01_learning/08_TME.md` | planned |

## In the Reference Package
- Layer: application.
- `CoEng`: 24 module folders; 1 arxml, 34 c, 57 h, 80 xml.
- `EngDem`: 8 module folders; 6 c, 9 h, 27 xml.
- `EngM`: 15 module folders; 10 c, 16 h, 44 xml.
- `EngStrt`: 14 module folders; 12 c, 2 h, 45 xml.
- `EngTmr`: 9 module folders; 3 arxml, 7 c, 4 h, 33 xml.
- `SysCo`: 13 module folders; 1 arxml, 10 c, 9 h, 25 xml.
- `TCE`: 6 module folders; 5 c, 17 xml.
- `TME`: 29 module folders; 20 c, 25 h, 54 xml.
- Package pages: [CoEng](./), [EngDem](./), [EngM](./), [EngStrt](./), [EngTmr](./), [SysCo](./), [TCE](./), [TME](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
