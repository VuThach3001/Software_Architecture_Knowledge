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
- NeoSIL_Tools — Python scripts on the build PC that prepare, connect and document the build of the virtual ECU.
- NeoVecuSup — Support library of the virtual ECU: a router between drivers and models, and helpers for the PC.
- NeoVBsw — Virtual basic software for the PC: scheduler, virtual drivers and buses, and models of the hardware around the software.

## Map
```mermaid
flowchart LR
  subgraph BUILD["While the software is built"]
    TC["NeoTOOLCONF<br/>tool chain"] --> ST["NeoSIL_Tools<br/>scripts"]
  end
  subgraph RUN["While the virtual ECU runs"]
    ORG["Original application, RTE,<br/>basic software, drivers"]
    SUP["NeoVecuSup<br/>router"]
    VB["NeoVBsw<br/>scheduler, virtual drivers, models"]
    VB -->|"calls tasks"| ORG
    ORG -->|"driver requests"| SUP
    SUP <--> VB
  end
  ST -->|"prepares"| RUN
  classDef sim fill:#fff3b0,color:#4a4010
  classDef app fill:#cfe8ff,color:#17324d
  classDef os fill:#e0e0e0,color:#222222
  class ST,SUP,VB sim
  class ORG app
  class TC os
```
*Yellow: the three packages of this cluster. One works before the program exists, two are parts of the program on the PC.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoSIL_Tools](01_learning/01_NeoSIL_Tools.md) · [practice](04_practice/01_NeoSIL_Tools.toml) | `01_learning/01_NeoSIL_Tools.md` | reviewed |
| 02 | [NeoVecuSup](01_learning/02_NeoVecuSup.md) · [practice](04_practice/02_NeoVecuSup.toml) | `01_learning/02_NeoVecuSup.md` | reviewed |
| 03 | [NeoVBsw](01_learning/03_NeoVBsw.md) · [practice](04_practice/03_NeoVBsw.toml) | `01_learning/03_NeoVBsw.md` | reviewed |

### Which package do I open?

| Package | Runs on | Replaces | Open it for | Not here but in |
|---|---|---|---|---|
| `NeoSIL_Tools` | The build PC, not in the program | Manual steps | A build step in Python that fails | The order of the steps: `NeoTOOLCONF` |
| `NeoVecuSup` | The PC, in the virtual ECU | No module, only the wires | A driver request without a receiver | The model that answers: `NeoVBsw` |
| `NeoVBsw` | The PC, in the virtual ECU | OS kernel, drivers, buses, chips | Wrong order of tasks, wrong answer of a chip or bus | The simulation branch of a driver: `Mcal` |

None of the three is part of the software in the real ECU. How they work together is explained in
[Simulation and CI](../../17_Simulation-and-CI/README.md).

## In the Reference Package
- Layer: simulation.
- `NeoSIL_Tools`: 1 module folders; folder of the workspace.
- `NeoVecuSup`: 9 module folders; 1 arxml, 5 c, 14 h, 1 java, 2 tpl.
- `NeoVBsw`: 78 module folders; 229 c, 164 h, 67 java, 2 tpl, 12 xml.
- Package pages: [NeoSIL_Tools](01_learning/01_NeoSIL_Tools.md), [NeoVecuSup](01_learning/02_NeoVecuSup.md), [NeoVBsw](01_learning/03_NeoVBsw.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
