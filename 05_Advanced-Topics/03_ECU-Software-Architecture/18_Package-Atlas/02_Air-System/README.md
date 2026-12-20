# Air System

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Air System cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoAirMod — Physical model of the air path: masses, pressures and temperatures in intake and exhaust manifolds.
- NeoBstCtl — Closed-loop control of boost pressure through the turbocharger actuator.
- NeoBstSet — Computes the boost-pressure setpoint from operating point and limits.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoAirMod | `01_learning/01_NeoAirMod.md` | planned |
| 02 | NeoBstCtl | `01_learning/02_NeoBstCtl.md` | planned |
| 03 | NeoBstSet | `01_learning/03_NeoBstSet.md` | planned |

## In the Reference Package
- Layer: application.
- `NeoAirMod`: 11 module folders; 5 c, 14 h, 21 xml.
- `NeoBstCtl`: 6 module folders; 3 c, 9 h, 12 xml.
- `NeoBstSet`: 2 module folders; 2 h, 3 xml.
- Package pages: [NeoAirMod](./), [NeoBstCtl](./), [NeoBstSet](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
