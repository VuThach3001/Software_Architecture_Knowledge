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
- NeoCoEng — Coordinates engine operating states and modes.
- NeoEngDem — Collects engine demands and limits (to verify).
- NeoEngM — Engine mechanics: friction, speed and related quantities (to verify).
- NeoEngStrt — Start and stop coordination of the engine.
- NeoEngTmr — Engine running times and timers.
- NeoSysCo — System observer and coordinator of system-level states (to verify).
- NeoTCE — Coordinates torque requests along the torque path.
- NeoTME — Torque model of the engine: conversion between torque and injection quantity.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoCoEng | `01_learning/01_NeoCoEng.md` | planned |
| 02 | NeoEngDem | `01_learning/02_NeoEngDem.md` | planned |
| 03 | NeoEngM | `01_learning/03_NeoEngM.md` | planned |
| 04 | NeoEngStrt | `01_learning/04_NeoEngStrt.md` | planned |
| 05 | NeoEngTmr | `01_learning/05_NeoEngTmr.md` | planned |
| 06 | NeoSysCo | `01_learning/06_NeoSysCo.md` | planned |
| 07 | NeoTCE | `01_learning/07_NeoTCE.md` | planned |
| 08 | NeoTME | `01_learning/08_NeoTME.md` | planned |

## In the Reference Package
- Layer: application.
- `NeoCoEng`: 24 module folders; 1 arxml, 34 c, 57 h, 80 xml.
- `NeoEngDem`: 8 module folders; 6 c, 9 h, 27 xml.
- `NeoEngM`: 15 module folders; 10 c, 16 h, 44 xml.
- `NeoEngStrt`: 14 module folders; 12 c, 2 h, 45 xml.
- `NeoEngTmr`: 9 module folders; 3 arxml, 7 c, 4 h, 33 xml.
- `NeoSysCo`: 13 module folders; 1 arxml, 10 c, 9 h, 25 xml.
- `NeoTCE`: 6 module folders; 5 c, 17 xml.
- `NeoTME`: 29 module folders; 20 c, 25 h, 54 xml.
- Package pages: [NeoCoEng](./), [NeoEngDem](./), [NeoEngM](./), [NeoEngStrt](./), [NeoEngTmr](./), [NeoSysCo](./), [NeoTCE](./), [NeoTME](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
