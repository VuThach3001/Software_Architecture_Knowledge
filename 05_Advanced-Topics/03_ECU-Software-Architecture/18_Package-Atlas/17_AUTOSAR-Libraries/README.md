# AUTOSAR Libraries

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the AUTOSAR Libraries cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoE2EServices — CRC routines, E2E library, E2E transformer and wrapper.
- NeoSecServices — Crypto stack, secure on-board communication, key management and intrusion detection.
- NeoSrvLibs — AUTOSAR math, interpolation and bit-handling libraries.
- NeoSrvPT — Powertrain-specific service functions: filters, debounce, ramps (to verify).

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoE2EServices | `01_learning/01_NeoE2EServices.md` | planned |
| 02 | NeoSecServices | `01_learning/02_NeoSecServices.md` | planned |
| 03 | NeoSrvLibs | `01_learning/03_NeoSrvLibs.md` | planned |
| 04 | NeoSrvPT | `01_learning/04_NeoSrvPT.md` | planned |

## In the Reference Package
- Layer: library.
- `NeoE2EServices`: 5 module folders; 8 arxml, 4 h, 64 tpl.
- `NeoSecServices`: 9 module folders; 7 arxml, 105 c, 110 h, 33 java, 193 tpl.
- `NeoSrvLibs`: 30 module folders; 22 arxml, 1000 c, 137 h, 1 java, 12 tpl.
- `NeoSrvPT`: 4 module folders; 209 c, 97 h, 4 xml.
- Package pages: [NeoE2EServices](./), [NeoSecServices](./), [NeoSrvLibs](./), [NeoSrvPT](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
