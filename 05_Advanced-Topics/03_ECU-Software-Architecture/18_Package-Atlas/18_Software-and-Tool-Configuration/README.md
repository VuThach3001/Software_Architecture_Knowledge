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
- NeoCEL — Common element library: conversions, units and shared constants, as legacy descriptions and as ARXML.
- NeoCELLCY — Small supplement to the element library: conversions of diagnosis test results and older lock names.
- NeoCELPrj — Project elements: conversions, units, fixed constants, common structures and basic headers.
- NeoConf — Project configuration: ECU configuration values, memory layout, OS schedule, top-level composition.
- NeoGConf — Global system constants for the build, for both tool families, and long names of labels.
- NeoPrjFrame — Root of the component tree: the project frame with a generated description of packages and older components.
- NeoMLLib — Inference functions for small models, and a table that learns at run time.
- NeoTOOLCONF — Tool and build-framework configuration.

## Map
```mermaid
flowchart TB
  F["NeoPrjFrame<br/>component tree"] --> B["Build"]
  T["NeoTOOLCONF<br/>tool settings"] --> B
  G["NeoGConf<br/>build constants"] --> B
  C["NeoConf<br/>project values"] --> B
  E["NeoCEL, NeoCELPrj,<br/>NeoCELLCY<br/>conversions, elements"] --> B
  B --> O["Software<br/>of the ECU"]
  R["NeoCdGen, NeoMLLib<br/>C code"] --> O
  classDef cfg fill:#fff3b0,color:#3a3000
  classDef srv fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class F,T,G,C,E cfg
  class R srv
  class B,O oth
```
*Seven packages describe or configure the software, and the build reads them. The other two, `NeoCdGen` and `NeoMLLib`, are mainly C code that runs in the ECU.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoCdGen — the runtime that generated code calls](01_learning/01_NeoCdGen.md) · [practice](04_practice/01_NeoCdGen.toml) | `01_learning/01_NeoCdGen.md` | reviewed |
| 02 | [NeoCEL — shared conversions, units and constants](01_learning/02_NeoCEL.md) · [practice](04_practice/02_NeoCEL.toml) | `01_learning/02_NeoCEL.md` | reviewed |
| 03 | [NeoCELLCY — a small supplement to the element library](01_learning/03_NeoCELLCY.md) · [practice](04_practice/03_NeoCELLCY.toml) | `01_learning/03_NeoCELLCY.md` | reviewed |
| 04 | [NeoCELPrj — project elements and the old basic headers](01_learning/04_NeoCELPrj.md) · [practice](04_practice/04_NeoCELPrj.toml) | `01_learning/04_NeoCELPrj.md` | reviewed |
| 05 | [NeoConf — where the values of the project are](01_learning/05_NeoConf.md) · [practice](04_practice/05_NeoConf.toml) | `01_learning/05_NeoConf.md` | reviewed |
| 06 | [NeoGConf — global constants that select what is built](01_learning/06_NeoGConf.md) · [practice](04_practice/06_NeoGConf.toml) | `01_learning/06_NeoGConf.md` | reviewed |
| 07 | [NeoPrjFrame — the root of the component tree](01_learning/07_NeoPrjFrame.md) · [practice](04_practice/07_NeoPrjFrame.toml) | `01_learning/07_NeoPrjFrame.md` | reviewed |
| 08 | [NeoMLLib — run a small trained model in the ECU](01_learning/08_NeoMLLib.md) · [practice](04_practice/08_NeoMLLib.toml) | `01_learning/08_NeoMLLib.md` | reviewed |
| 09 | [NeoTOOLCONF — settings and templates for the build tools](01_learning/09_NeoTOOLCONF.md) · [practice](04_practice/09_NeoTOOLCONF.toml) | `01_learning/09_NeoTOOLCONF.md` | reviewed |

### Which package do I open?

**Settings and values**

| Package | Holds | Open it for | Not here, but in |
|---|---|---|---|
| `NeoConf` | Configuration values, schedule, memory layout, composition | The value of a module | Values from the network: `NeoComVeh` |
| `NeoGConf` | Global constants of the build | The reason why a part of the software is not built | Run-time switches: `NeoSysVar` |
| `NeoTOOLCONF` | Settings and templates of tools | The behaviour of a generator or of the build | Tool versions: root folder |
| `NeoPrjFrame` | Tree of packages and older components | The structure of the project | All parts with versions: `ProjectComponents.json` in the root folder. Build settings: `NeoTOOLCONF` |

**Four names that look alike**

| Package | Holds | Open it for | Form |
|---|---|---|---|
| `NeoCel` (cluster 12) | Base types, compiler keywords, MemMap | A type or a keyword in C code | Templates, few headers |
| `NeoCEL` | Common conversions, units, constants | The resolution or unit of a signal | Descriptions only |
| `NeoCELPrj` | Project conversions, fixed constants, structure types, older basic headers | A resolution constant, an older type name | Descriptions and headers |
| `NeoCELLCY` | Conversions of test results, older lock names | An older lock name | One data file, one header |

**Code**

| Package | Holds | Open it for | Not here, but in |
|---|---|---|---|
| `NeoCdGen` | Macros and functions for generated code | An unknown macro in a generated component | The algorithm: `NeoSrvPT`, `NeoSrvLibs` |
| `NeoMLLib` | Inference functions | The calculation of a small model | Model data: the component that uses it |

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
- Package pages: [NeoCdGen](01_learning/01_NeoCdGen.md), [NeoCEL](01_learning/02_NeoCEL.md), [NeoCELLCY](01_learning/03_NeoCELLCY.md), [NeoCELPrj](01_learning/04_NeoCELPrj.md), [NeoConf](01_learning/05_NeoConf.md), [NeoGConf](01_learning/06_NeoGConf.md), [NeoPrjFrame](01_learning/07_NeoPrjFrame.md), [NeoMLLib](01_learning/08_NeoMLLib.md), [NeoTOOLCONF](01_learning/09_NeoTOOLCONF.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
