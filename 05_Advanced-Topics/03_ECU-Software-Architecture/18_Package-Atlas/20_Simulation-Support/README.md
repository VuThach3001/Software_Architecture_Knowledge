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
- SIL_Tools — Scripts that build and patch a virtual ECU.
- VecuSup — Support code for running the software as a virtual ECU.
- vBSW — Stubs of basic-software modules for software-in-the-loop.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | SIL_Tools | `01_learning/01_SIL_Tools.md` | planned |
| 02 | VecuSup | `01_learning/02_VecuSup.md` | planned |
| 03 | vBSW | `01_learning/03_vBSW.md` | planned |

## In the Reference Package
- Layer: simulation.
- `SIL_Tools`: 1 module folders; folder of the workspace.
- `VecuSup`: 9 module folders; 1 arxml, 5 c, 14 h, 1 java, 2 tpl.
- `vBSW`: 78 module folders; 229 c, 164 h, 67 java, 2 tpl, 12 xml.
- Package pages: [SIL_Tools](./), [VecuSup](./), [vBSW](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
