# Complex Drivers

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Complex Drivers cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- CDShdG — Helper functions shared by complex drivers that use the generic timer module (to verify).
- DosCpt — Complex driver for the urea dosing pump and valve.
- Epm — Crank and cam signal processing, engine position and speed.
- ESVlv — Drive and adaptation of solenoid valves (to verify).
- InjVlv — Complex driver that drives the injector power stages.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | CDShdG | `01_learning/01_CDShdG.md` | planned |
| 02 | DosCpt | `01_learning/02_DosCpt.md` | planned |
| 03 | Epm | `01_learning/03_Epm.md` | planned |
| 04 | ESVlv | `01_learning/04_ESVlv.md` | planned |
| 05 | InjVlv | `01_learning/05_InjVlv.md` | planned |

## In the Reference Package
- Layer: complex-driver.
- `CDShdG`: 2 module folders; 2 c, 6 h, 2 xml.
- `DosCpt`: 24 module folders; 2 arxml, 23 c, 30 h, 64 xml.
- `Epm`: 63 module folders; 7 arxml, 47 c, 173 h, 82 xml.
- `ESVlv`: 19 module folders; 15 c, 25 h, 59 xml.
- `InjVlv`: 40 module folders; 4 arxml, 41 c, 125 h, 71 xml.
- Package pages: [CDShdG](./), [DosCpt](./), [Epm](./), [ESVlv](./), [InjVlv](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
