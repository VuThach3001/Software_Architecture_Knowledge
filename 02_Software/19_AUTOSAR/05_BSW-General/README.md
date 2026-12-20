# BSW General

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Rules every basic-software module follows: file structure, types, compiler abstraction, memory mapping, main functions, error reporting, version checks and configuration classes.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ AUTOSAR Basics | AUTOSAR Tutorial | Architecture | Automotive](https://www.youtube.com/watch?v=7b5BY1IAfwY)
  - [🎞️ Introduction to AUTOSAR](https://www.youtube.com/watch?v=NfZI8wvgZPo)
  - [🎞️ Udemy - Autosar Architecture (Learn from Scratch with Demo)](https://www.udemy.com/course/autosar-architecture/)
- 📝 Articles:
  - [📝 OSEK OS Overview](https://www.autosartoday.com/posts/osek_os_overview)
- 🔗 Links:
  - [🔗 AUTOSAR Standards](https://www.autosar.org/standards)
  - [💎 🔗 OSEK/VDX Operating System Specification 2.2.3](https://www.osek-vdx.org/mirror/os223.pdf)
  - [💎 🔗 OSEK/VDX OIL (OSEK Implementation Language) Specification 2.4.1](https://www.osek-vdx.org/mirror/oil241.pdf)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_BSWGeneral.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SRS_BSWGeneral.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_StandardTypes.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_PlatformTypes.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_CompilerAbstraction.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_MemoryMapping.pdf` — Memory (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Module file structure and names (`<Mip>_Cfg.h`, `<Mip>_PBcfg.c`)
- Standard and platform types
- Compiler abstraction
- Memory mapping
- Init and main functions
- Development and production errors
- Version checks
- Configuration classes: pre-compile, link-time, post-build
- `<Ma>` versus `<Mip>`: module abbreviation versus implementation prefix with vendor id and API infix
- One door to types: modules include `Std_Types.h` (or `ComStack_Types.h`), which brings `Platform_Types.h` and `Compiler.h`
- Compiler abstraction decides how things are reached, memory mapping which section, the linker file where
- Only EcuM and BswM call `<Mip>_Init`; only the BSW scheduler calls `<Mip>_MainFunction`
- Six error types: development, runtime, transient (Det); production, extended production (Dem); security events
- Inter-module checks compare AUTOSAR release major and minor of every foreign header (R19-11 = 4.5.0)

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [BSW module structure and file names](01_learning/01_bsw_module_structure_and_file_names.md) · [practice](04_practice/01_bsw_module_structure_and_file_names.toml) | `01_learning/01_bsw_module_structure_and_file_names.md` | reviewed |
| 02 | [Standard and platform types](01_learning/02_standard_and_platform_types.md) · [practice](04_practice/02_standard_and_platform_types.toml) | `01_learning/02_standard_and_platform_types.md` | reviewed |
| 03 | [Compiler abstraction](01_learning/03_compiler_abstraction.md) · [practice](04_practice/03_compiler_abstraction.toml) | `01_learning/03_compiler_abstraction.md` | reviewed |
| 04 | [Memory mapping](01_learning/04_memory_mapping.md) · [practice](04_practice/04_memory_mapping.toml) | `01_learning/04_memory_mapping.md` | reviewed |
| 05 | [Main functions and init](01_learning/05_main_functions_and_init.md) · [practice](04_practice/05_main_functions_and_init.toml) | `01_learning/05_main_functions_and_init.md` | reviewed |
| 06 | [Development and production errors](01_learning/06_development_and_production_errors.md) · [practice](04_practice/06_development_and_production_errors.toml) | `01_learning/06_development_and_production_errors.md` | reviewed |
| 07 | [Version checks](01_learning/07_version_checks.md) · [practice](04_practice/07_version_checks.toml) | `01_learning/07_version_checks.md` | reviewed |
| 08 | [Configuration classes - pre-compile, link time, post-build](01_learning/08_config_classes_precompile_link_postbuild.md) · [practice](04_practice/08_config_classes_precompile_link_postbuild.toml) | `01_learning/08_config_classes_precompile_link_postbuild.md` | reviewed |

## Map
```mermaid
flowchart LR
    N1["BSW module structure and file names"] --> N2["Standard and platform types"]
    N2 --> N3["Compiler abstraction"]
    N3 --> N4["Memory mapping"]
    N1 --> N5["Main functions and init"]
    N5 --> N6["Development and production errors"]
    N1 --> N7["Version checks"]
    N2 --> N7
    N5 --> N8["Configuration classes - pre-compile, link time, post-build"]
    N4 --> N8
    classDef base fill:#e0e0e0,stroke:#666
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef gen fill:#fff3b0,stroke:#a89120
    class N1,N2,N3,N4 base
    class N5,N6,N7 srv
    class N8 gen
```
*Read top to bottom: files and types first, then how they are compiled and placed, then the run-time rules every module shares.*

## In the Reference Package
- Every BSW module of the reference package follows this file pattern; generated configuration files land in `_neoout`.
- A module's files sit in three places: the package folder (e.g. `NeoCanStack/CanIf`, one source file per function group), generated configuration in `_neoout`, and generated memory-mapping headers in `_neogen/neobuild/filegroup/includes/armemmap` (269 BSW, 1,072 component headers in `neortecfggen`).
- Base headers come from the `NeoCel` package: a 32-bit little-endian `Platform_Types.h`, a `Compiler.h` whose memory classes expand to nothing, and two project extension headers the standard does not foresee.
- Module inits are called from `EcuM_AL_DriverInitOne` in `_neoout/EcuM_Cfg_Startup.c`, most through memory-protection wrappers; main functions from 97 generated OS task bodies.
- Det keeps a 10-entry error buffer and does not halt on development errors (its one hook only records them); most development-error switches are on.
- Most modules publish AUTOSAR 4.5, some still 4.2; in about half of the files with inter-module version checks (88 of 183) every check is commented out.
- Configuration is mostly pre-compile and post-build: 72 `*_PBcfg.c`, only 3 `*_Lcfg.c`, one EcuM configuration set. A `_PBcfg.c` is no proof of post-build — CanIf has one but is configured as pre-compile — and all post-build data lands in the default read-only section.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
