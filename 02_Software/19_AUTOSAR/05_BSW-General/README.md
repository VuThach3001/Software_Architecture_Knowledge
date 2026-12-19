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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | BSW module structure and file names | `01_learning/01_bsw_module_structure_and_file_names.md` | planned |
| 02 | Standard and platform types | `01_learning/02_standard_and_platform_types.md` | planned |
| 03 | Compiler abstraction | `01_learning/03_compiler_abstraction.md` | planned |
| 04 | Memory mapping | `01_learning/04_memory_mapping.md` | planned |
| 05 | Main functions and init | `01_learning/05_main_functions_and_init.md` | planned |
| 06 | Development and production errors | `01_learning/06_development_and_production_errors.md` | planned |
| 07 | Version checks | `01_learning/07_version_checks.md` | planned |
| 08 | Config classes precompile link postbuild | `01_learning/08_config_classes_precompile_link_postbuild.md` | planned |

## In the Reference Package
- Every BSW module of the reference package follows this file pattern; generated configuration files land in `_out`.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
