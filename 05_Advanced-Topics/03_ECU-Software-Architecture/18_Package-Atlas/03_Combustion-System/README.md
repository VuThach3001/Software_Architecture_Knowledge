# Combustion System

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Combustion System cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- CmbCtl — Controls combustion quantities such as start of combustion or air-fuel ratio targets (to verify).
- CmbEst — Estimates combustion quantities that are not measured directly.
- GlwSys — Glow-plug control for cold start and post-glow.
- LamAd — Adapts fuel or air quantities from the measured oxygen content.
- MisfDet — Detects misfires from crank-speed variations for OBD.
- TWCor — Corrections between requested and produced inner torque (to verify).

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | CmbCtl | `01_learning/01_CmbCtl.md` | planned |
| 02 | CmbEst | `01_learning/02_CmbEst.md` | planned |
| 03 | GlwSys | `01_learning/03_GlwSys.md` | planned |
| 04 | LamAd | `01_learning/04_LamAd.md` | planned |
| 05 | MisfDet | `01_learning/05_MisfDet.md` | planned |
| 06 | TWCor | `01_learning/06_TWCor.md` | planned |

## In the Reference Package
- Layer: application.
- `CmbCtl`: 45 module folders; 34 c, 87 h, 113 xml.
- `CmbEst`: 10 module folders; 4 c, 11 h, 17 xml.
- `GlwSys`: 8 module folders; 6 c, 32 h, 36 xml.
- `LamAd`: 12 module folders; 6 c, 30 h, 29 xml.
- `MisfDet`: 24 module folders; 22 c, 35 h, 84 xml.
- `TWCor`: 6 module folders; 3 c, 9 h, 14 xml.
- Package pages: [CmbCtl](./), [CmbEst](./), [GlwSys](./), [LamAd](./), [MisfDet](./), [TWCor](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
