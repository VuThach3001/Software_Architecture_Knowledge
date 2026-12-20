# Software and Tool Configuration

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Software and Tool Configuration cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoCdGen — Runtime macros and functions used by model-generated code.
- NeoCEL — Common element library (to verify).
- NeoCELLCY — Lifecycle variant of the element library (to verify).
- NeoCELPrj — Project part of the element library (to verify).
- NeoConf — Project configuration: ECU configuration values, memory layout, OS schedule, top-level composition.
- NeoGConf — Global system constants and conditions.
- NeoPrjFrame — Project frame and build settings (to verify).
- NeoMLLib — Inference functions for small models.
- NeoTOOLCONF — Tool and build-framework configuration.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoCdGen | `01_learning/01_NeoCdGen.md` | planned |
| 02 | NeoCEL | `01_learning/02_NeoCEL.md` | planned |
| 03 | NeoCELLCY | `01_learning/03_NeoCELLCY.md` | planned |
| 04 | NeoCELPrj | `01_learning/04_NeoCELPrj.md` | planned |
| 05 | NeoConf | `01_learning/05_NeoConf.md` | planned |
| 06 | NeoGConf | `01_learning/06_NeoGConf.md` | planned |
| 07 | NeoPrjFrame | `01_learning/07_NeoPrjFrame.md` | planned |
| 08 | NeoMLLib | `01_learning/08_NeoMLLib.md` | planned |
| 09 | NeoTOOLCONF | `01_learning/09_NeoTOOLCONF.md` | planned |

## In the Reference Package
- Layer: configuration.
- `NeoCdGen`: 4 module folders; 102 c, 157 h, 3 xml.
- `NeoCEL`: 5 module folders; 2 arxml, 3 xml.
- `NeoCELLCY`: 2 module folders; 1 h, 2 xml.
- `NeoCELPrj`: 17 module folders; 5 h, 16 xml.
- `NeoConf`: 88 module folders; 223 arxml, 61 c, 305 h, 41 java, 6 tpl, 111 xml.
- `NeoGConf`: 3 module folders; 2 arxml, 2 xml.
- `NeoPrjFrame`: 1 module folders; 2 xml.
- `NeoMLLib`: 7 module folders; 9 c, 36 h, 6 xml.
- `NeoTOOLCONF`: 6 module folders; 2 h, 22 tpl, 7 xml.
- Package pages: [NeoCdGen](./), [NeoCEL](./), [NeoCELLCY](./), [NeoCELPrj](./), [NeoConf](./), [NeoGConf](./), [NeoPrjFrame](./), [NeoMLLib](./), [NeoTOOLCONF](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
