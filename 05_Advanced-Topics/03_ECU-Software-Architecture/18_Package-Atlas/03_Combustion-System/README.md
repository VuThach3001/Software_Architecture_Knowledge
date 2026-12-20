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
- NeoCmbCtl — Controls combustion quantities such as start of combustion or air-fuel ratio targets (to verify).
- NeoCmbEst — Estimates combustion quantities that are not measured directly.
- NeoGlwSys — Glow-plug control for cold start and post-glow.
- NeoLamAd — Adapts fuel or air quantities from the measured oxygen content.
- NeoMisfDet — Detects misfires from crank-speed variations for OBD.
- NeoTWCor — Corrections between requested and produced inner torque (to verify).

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoCmbCtl | `01_learning/01_NeoCmbCtl.md` | planned |
| 02 | NeoCmbEst | `01_learning/02_NeoCmbEst.md` | planned |
| 03 | NeoGlwSys | `01_learning/03_NeoGlwSys.md` | planned |
| 04 | NeoLamAd | `01_learning/04_NeoLamAd.md` | planned |
| 05 | NeoMisfDet | `01_learning/05_NeoMisfDet.md` | planned |
| 06 | NeoTWCor | `01_learning/06_NeoTWCor.md` | planned |

## In the Reference Package
- Layer: application.
- `NeoCmbCtl`: 45 module folders; 34 c, 87 h, 113 xml.
- `NeoCmbEst`: 10 module folders; 4 c, 11 h, 17 xml.
- `NeoGlwSys`: 8 module folders; 6 c, 32 h, 36 xml.
- `NeoLamAd`: 12 module folders; 6 c, 30 h, 29 xml.
- `NeoMisfDet`: 24 module folders; 22 c, 35 h, 84 xml.
- `NeoTWCor`: 6 module folders; 3 c, 9 h, 14 xml.
- Package pages: [NeoCmbCtl](./), [NeoCmbEst](./), [NeoGlwSys](./), [NeoLamAd](./), [NeoMisfDet](./), [NeoTWCor](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
