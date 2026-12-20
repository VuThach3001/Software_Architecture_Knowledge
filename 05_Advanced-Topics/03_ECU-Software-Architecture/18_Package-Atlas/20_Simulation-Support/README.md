# Simulation Support

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Simulation Support cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoSIL_Tools — Scripts that build and patch a virtual ECU.
- NeoVecuSup — Support code for running the software as a virtual ECU.
- NeoVBsw — Stubs of basic-software modules for software-in-the-loop.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoSIL_Tools | `01_learning/01_NeoSIL_Tools.md` | planned |
| 02 | NeoVecuSup | `01_learning/02_NeoVecuSup.md` | planned |
| 03 | NeoVBsw | `01_learning/03_NeoVBsw.md` | planned |

## In the Reference Package
- Layer: simulation.
- `NeoSIL_Tools`: 1 module folders; folder of the workspace.
- `NeoVecuSup`: 9 module folders; 1 arxml, 5 c, 14 h, 1 java, 2 tpl.
- `NeoVBsw`: 78 module folders; 229 c, 164 h, 67 java, 2 tpl, 12 xml.
- Package pages: [NeoSIL_Tools](./), [NeoVecuSup](./), [NeoVBsw](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
