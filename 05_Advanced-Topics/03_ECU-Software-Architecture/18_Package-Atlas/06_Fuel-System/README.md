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
- NeoFlSply — Low- and high-pressure fuel supply, including rail-pressure control.
- NeoInjCor — Corrections of injection quantities and timings.
- NeoInjHyd — Hydraulic models of the injectors and the rail.
- NeoInjSet — Setpoints of injection pattern, quantities and timing.
- NeoInjSys — Turns setpoints into injection pulses per cylinder.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoFlSply | `01_learning/01_NeoFlSply.md` | planned |
| 02 | NeoInjCor | `01_learning/02_NeoInjCor.md` | planned |
| 03 | NeoInjHyd | `01_learning/03_NeoInjHyd.md` | planned |
| 04 | NeoInjSet | `01_learning/04_NeoInjSet.md` | planned |
| 05 | NeoInjSys | `01_learning/05_NeoInjSys.md` | planned |

## In the Reference Package
- Layer: application.
- `NeoFlSply`: 44 module folders; 4 arxml, 34 c, 82 h, 147 xml.
- `NeoInjCor`: 8 module folders; 4 c, 13 h, 18 xml.
- `NeoInjHyd`: 29 module folders; 25 c, 65 h, 92 xml.
- `NeoInjSet`: 24 module folders; 21 c, 32 h, 62 xml.
- `NeoInjSys`: 21 module folders; 15 c, 51 h, 74 xml.
- Package pages: [NeoFlSply](./), [NeoInjCor](./), [NeoInjHyd](./), [NeoInjSet](./), [NeoInjSys](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
