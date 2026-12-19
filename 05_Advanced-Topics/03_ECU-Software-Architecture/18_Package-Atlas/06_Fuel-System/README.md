# Fuel System

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Fuel System cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- FlSply — Low- and high-pressure fuel supply, including rail-pressure control.
- InjCor — Corrections of injection quantities and timings.
- InjHyd — Hydraulic models of the injectors and the rail.
- InjSet — Setpoints of injection pattern, quantities and timing.
- InjSys — Turns setpoints into injection pulses per cylinder.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | FlSply | `01_learning/01_FlSply.md` | planned |
| 02 | InjCor | `01_learning/02_InjCor.md` | planned |
| 03 | InjHyd | `01_learning/03_InjHyd.md` | planned |
| 04 | InjSet | `01_learning/04_InjSet.md` | planned |
| 05 | InjSys | `01_learning/05_InjSys.md` | planned |

## In the Reference Package
- Layer: application.
- `FlSply`: 44 module folders; 4 arxml, 34 c, 82 h, 147 xml.
- `InjCor`: 8 module folders; 4 c, 13 h, 18 xml.
- `InjHyd`: 29 module folders; 25 c, 65 h, 92 xml.
- `InjSet`: 24 module folders; 21 c, 32 h, 62 xml.
- `InjSys`: 21 module folders; 15 c, 51 h, 74 xml.
- Package pages: [FlSply](./), [InjCor](./), [InjHyd](./), [InjSet](./), [InjSys](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
