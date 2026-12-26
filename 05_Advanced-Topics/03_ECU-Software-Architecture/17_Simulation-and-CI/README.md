# Simulation and CI

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Running the software without hardware and keeping builds healthy: virtual ECU, virtual BSW stubs, SIL build scripts, CI reports and the timing-model export.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Virtual ECU
- Virtual BSW stubs
- SIL build scripts
- CI reports
- Timing-model export

## Map
```mermaid
flowchart TB
  A["01 · Virtual ECU<br/>What runs on the PC?"] --> B["02 · Virtual BSW stubs<br/>What stands in for the hardware?"]
  A --> C["03 · SIL build scripts<br/>How is it built?"]
  B --> C
  C --> D["04 · CI reports<br/>Is the build good?"]
  D --> E["05 · Timing model export<br/>What about time?"]
  A -.->|"cannot answer"| E
  classDef sim fill:#fff3b0,color:#4a4010
  classDef ci fill:#cfe8ff,color:#17324d
  class A,B,C sim
  class D,E ci
```
*Notes 01 to 03 explain the software on the PC. Notes 04 and 05 explain how a server and other tools judge the build, including the timing question that the simulation leaves open.*

## Notes
Each note has seven practice items in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Virtual ECU](01_learning/01_virtual_ecu.md) · [practice](04_practice/01_virtual_ecu.toml) | `01_learning/01_virtual_ecu.md` | reviewed |
| 02 | [Virtual BSW stubs](01_learning/02_virtual_bsw_stubs.md) · [practice](04_practice/02_virtual_bsw_stubs.toml) | `01_learning/02_virtual_bsw_stubs.md` | reviewed |
| 03 | [SIL build scripts](01_learning/03_sil_build_scripts.md) · [practice](04_practice/03_sil_build_scripts.toml) | `01_learning/03_sil_build_scripts.md` | reviewed |
| 04 | [CI reports](01_learning/04_ci_reports.md) · [practice](04_practice/04_ci_reports.toml) | `01_learning/04_ci_reports.md` | reviewed |
| 05 | [Timing model export](01_learning/05_timing_model_export.md) · [practice](04_practice/05_timing_model_export.toml) | `01_learning/05_timing_model_export.md` | reviewed |

## In the Reference Package
- `NeoVBsw`, `NeoVecuSup`, `NeoSIL_Tools`, `_ci`; a model in AMALTHEA format is exported from the ELF. It holds structure, cores and priorities, but no periods and no execution times (note 05).
- Package pages: [NeoVBsw](../18_Package-Atlas/20_Simulation-Support/), [NeoVecuSup](../18_Package-Atlas/20_Simulation-Support/), [NeoSIL_Tools](../18_Package-Atlas/20_Simulation-Support/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
