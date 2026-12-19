# Compiler and Linker

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
How generated and static C becomes one ELF: compiler suite and target options, the flags that matter, compile groups, the compiler-abstraction tool, archives, the memory-layout inventory turned into a linker file, section naming and the three-step link.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_CompilerAbstraction.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_MemoryMapping.pdf` — Memory (R19-11)

## Key Concepts
- Green Hills compiler for Cortex-R52 (Thumb, single-precision FPU)
- Flags: `-c99 -Omax`, per-function and per-data sections, strict checks
- Compile groups and the flag authorisation list
- Compiler suite abstraction layer
- Archives: project, OS, reduced OS, prebuilt libraries
- Linker file from `locate.inv` and `group.inv`
- Section names encode OS application, core and init class
- Link: relocatable → variable reduction → absolute

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Compiler suite and target options | `01_learning/01_compiler_suite_and_target_options.md` | planned |
| 02 | Compiler flags explained | `01_learning/02_compiler_flags_explained.md` | planned |
| 03 | Compile groups and flag authorisation | `01_learning/03_compile_groups_and_flag_authorisation.md` | planned |
| 04 | Compiler abstraction tool | `01_learning/04_compiler_abstraction_tool.md` | planned |
| 05 | Assemble compile archive | `01_learning/05_assemble_compile_archive.md` | planned |
| 06 | Memory layout inventory to linker file | `01_learning/06_memory_layout_inventory_to_linker_file.md` | planned |
| 07 | Linker file anatomy | `01_learning/07_linker_file_anatomy.md` | planned |
| 08 | Section naming core partition init class | `01_learning/08_section_naming_core_partition_init_class.md` | planned |
| 09 | Three step link | `01_learning/09_three_step_link.md` | planned |
| 10 | Reading the map file | `01_learning/10_reading_the_map_file.md` | planned |

## In the Reference Package
- About 6,600 compile entries; the compile stage takes about 19 minutes in a full build.
- The generated linker file (about 106,000 lines) is in `_gen/swb/module/build/`.
- Memory regions: reset vector, code and data-set flash areas, overlay RAM, cluster RAM, per-core TCM, system RAM.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
