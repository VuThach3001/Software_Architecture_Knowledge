# Libraries

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Libraries: AUTOSAR math, powertrain services, the platform service library, the code-generator runtime, conversion and element libraries, machine learning and signal quality.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_MFXLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_IFXLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_BFXLibrary.pdf` — Libraries (R19-11)

## Key Concepts
- AUTOSAR math libraries
- Powertrain service libraries
- Platform service library
- Code-generator runtime
- Conversion and element libraries
- Machine-learning library
- Signal quality

## Map

```mermaid
flowchart TD
  N04["Code generator runtime"] --> N02["Powertrain service libraries"]
  N02 --> N01["Math libraries"]
  N06["Machine learning library"] --> N02
  N07["Signal quality"] --> N02
  N05["Conversion and element libraries"] -.->|"meaning of raw values"| N02
  N03["Platform service library"] --> P["Processor and memory"]
  classDef gen fill:#cfe8ff,color:#152f43
  classDef lib fill:#e6d9ff,color:#302448
  classDef data fill:#d9f2d9,color:#193c2c
  class N04,N06,N07 gen
  class N01,N02,N03 lib
  class N05,P data
```
*Solid arrows are calls. The dotted arrow is a description that is used only while building.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name):

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Math libraries](01_learning/01_math_libraries.md) · [practice](04_practice/01_math_libraries.toml) | `01_learning/01_math_libraries.md` | reviewed |
| 02 | [Powertrain service libraries](01_learning/02_powertrain_service_libraries.md) · [practice](04_practice/02_powertrain_service_libraries.toml) | `01_learning/02_powertrain_service_libraries.md` | reviewed |
| 03 | [Platform service library](01_learning/03_platform_service_library.md) · [practice](04_practice/03_platform_service_library.toml) | `01_learning/03_platform_service_library.md` | reviewed |
| 04 | [Code generator runtime](01_learning/04_code_generator_runtime.md) · [practice](04_practice/04_code_generator_runtime.toml) | `01_learning/04_code_generator_runtime.md` | reviewed |
| 05 | [Conversion and element libraries](01_learning/05_conversion_and_element_libraries.md) · [practice](04_practice/05_conversion_and_element_libraries.toml) | `01_learning/05_conversion_and_element_libraries.md` | reviewed |
| 06 | [Machine learning library](01_learning/06_machine_learning_library.md) · [practice](04_practice/06_machine_learning_library.toml) | `01_learning/06_machine_learning_library.md` | reviewed |
| 07 | [Signal quality](01_learning/07_signal_quality.md) · [practice](04_practice/07_signal_quality.toml) | `01_learning/07_signal_quality.md` | reviewed |

## In the Reference Package
- `NeoSrvLibs` (Bfx, Efx, Ifl, Ifx, Mfl, Mfx; about 1,000 C files), `NeoSrvPT`, `NeoBswLib/neo_BswSrv`, `NeoCdGen`, `NeoCEL`, `NeoCELLCY`, `NeoCELPrj`, `NeoMLLib`, `NeoSigQly`.
- Package pages: [NeoSrvLibs](../../18_Package-Atlas/17_AUTOSAR-Libraries/), [NeoSrvPT](../../18_Package-Atlas/17_AUTOSAR-Libraries/), [NeoBswLib](../../18_Package-Atlas/12_Infrastructure/), [NeoCdGen](../../18_Package-Atlas/18_Software-and-Tool-Configuration/), [NeoMLLib](../../18_Package-Atlas/18_Software-and-Tool-Configuration/), [NeoSigQly](../../18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
