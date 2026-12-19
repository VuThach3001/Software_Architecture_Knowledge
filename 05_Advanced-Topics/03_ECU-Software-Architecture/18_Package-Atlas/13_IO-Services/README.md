# IO Services

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the IO Services cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- DEDia — Diagnosis services for device encapsulation (to verify).
- IoExtDev — Drivers for external power-stage, supervisor and IO chips.
- IoSrv — IO signal and IO diagnosis services between MCAL and device encapsulation.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | DEDia | `01_learning/01_DEDia.md` | planned |
| 02 | IoExtDev | `01_learning/02_IoExtDev.md` | planned |
| 03 | IoSrv | `01_learning/03_IoSrv.md` | planned |

## In the Reference Package
- Layer: ecu-abstraction.
- `DEDia`: 12 module folders; 19 c, 34 h, 19 xml.
- `IoExtDev`: 18 module folders; 18 arxml, 235 c, 67 h, 184 java, 72 tpl, 3 xml.
- `IoSrv`: 19 module folders; 18 arxml, 117 c, 77 h, 43 java, 46 tpl, 7 xml.
- Package pages: [DEDia](./), [IoExtDev](./), [IoSrv](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
