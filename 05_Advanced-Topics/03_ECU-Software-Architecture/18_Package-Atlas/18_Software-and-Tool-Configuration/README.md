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
- CdGen — Runtime macros and functions used by model-generated code.
- CEL — Common element library (to verify).
- CELLCY — Lifecycle variant of the element library (to verify).
- CELPrj — Project part of the element library (to verify).
- Conf — Project configuration: ECU configuration values, memory layout, OS schedule, top-level composition.
- GConf — Global system constants and conditions.
- MEDC — Project frame and build settings (to verify).
- MLLib — Inference functions for small models.
- TOOLCONF — Tool and build-framework configuration.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | CdGen | `01_learning/01_CdGen.md` | planned |
| 02 | CEL | `01_learning/02_CEL.md` | planned |
| 03 | CELLCY | `01_learning/03_CELLCY.md` | planned |
| 04 | CELPrj | `01_learning/04_CELPrj.md` | planned |
| 05 | Conf | `01_learning/05_Conf.md` | planned |
| 06 | GConf | `01_learning/06_GConf.md` | planned |
| 07 | MEDC | `01_learning/07_MEDC.md` | planned |
| 08 | MLLib | `01_learning/08_MLLib.md` | planned |
| 09 | TOOLCONF | `01_learning/09_TOOLCONF.md` | planned |

## In the Reference Package
- Layer: configuration.
- `CdGen`: 4 module folders; 102 c, 157 h, 3 xml.
- `CEL`: 5 module folders; 2 arxml, 3 xml.
- `CELLCY`: 2 module folders; 1 h, 2 xml.
- `CELPrj`: 17 module folders; 5 h, 16 xml.
- `Conf`: 88 module folders; 223 arxml, 61 c, 305 h, 41 java, 6 tpl, 111 xml.
- `GConf`: 3 module folders; 2 arxml, 2 xml.
- `MEDC`: 1 module folders; 2 xml.
- `MLLib`: 7 module folders; 9 c, 36 h, 6 xml.
- `TOOLCONF`: 6 module folders; 2 h, 22 tpl, 7 xml.
- Package pages: [CdGen](./), [CEL](./), [CELLCY](./), [CELPrj](./), [Conf](./), [GConf](./), [MEDC](./), [MLLib](./), [TOOLCONF](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
