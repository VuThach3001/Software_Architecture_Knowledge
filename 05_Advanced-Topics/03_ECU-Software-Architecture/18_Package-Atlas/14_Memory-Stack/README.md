# Memory Stack

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Memory Stack cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Mem — Memory stack from NvM down to the flash drivers: memory abstraction, flash emulation with its file system, EEPROM adapter for older functions, memory diagnosis.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Mem — the package for data that survives power-off](01_learning/01_Mem.md) · [practice](04_practice/01_Mem.toml) | `01_learning/01_Mem.md` | reviewed |

## In the Reference Package
- Layer: services.
- `Mem`: 17 module folders; 46 arxml, 237 c, 206 h, 124 java, 79 tpl, 3 xml.
- Package pages: [Mem](01_learning/01_Mem.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
