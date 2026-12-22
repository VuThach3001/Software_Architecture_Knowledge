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
- Link: relocatable → reference adaptation for message copies → absolute
- Placement lists (fixed, safety, customer, access frequency) decide where default sections go
- Two maps: the relocatable map for origins, the final map for addresses

## Map

```mermaid
flowchart TD
  N01["Compiler suite and target options"] --> N02["Compiler flags explained"]
  N02 --> N03["Compile groups and flag authorisation"]
  N03 --> N04["Compiler abstraction tool"]
  N04 --> N05["Assemble, compile, archive"]
  N06["Memory layout inventory to linker file"] --> N07["Linker file anatomy"]
  N02 --> N08["Section naming: core, partition, init class"]
  N06 --> N08
  N07 --> N08
  N05 --> N09["Three-step link"]
  N06 --> N09
  N08 --> N09
  N09 --> N10["Reading the map file"]
  classDef tool fill:#cfe8ff
  classDef layout fill:#fff3b0
  classDef link fill:#ffe4b3
  class N01,N02,N03,N04,N05 tool
  class N06,N07,N08 layout
  class N09,N10 link
```
*Two strands meet in the link: the compile strand (blue) produces objects and archives, the memory-layout strand (yellow) produces the linker files and the section names; the link and its map (orange) join them.*

![From compile groups to a linked ELF, step by step](01_learning/assets/09_three_step_link-sources-to-elf.svg)

*Animated: the eight steps from compile groups to the hex file light up in order; steps 4–6 are the three-step link.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Compiler suite and target options](01_learning/01_compiler_suite_and_target_options.md) · [practice](04_practice/01_compiler_suite_and_target_options.toml) | `01_learning/01_compiler_suite_and_target_options.md` | reviewed |
| 02 | [Compiler flags explained](01_learning/02_compiler_flags_explained.md) · [practice](04_practice/02_compiler_flags_explained.toml) | `01_learning/02_compiler_flags_explained.md` | reviewed |
| 03 | [Compile groups and flag authorisation](01_learning/03_compile_groups_and_flag_authorisation.md) · [practice](04_practice/03_compile_groups_and_flag_authorisation.toml) | `01_learning/03_compile_groups_and_flag_authorisation.md` | reviewed |
| 04 | [Compiler abstraction tool](01_learning/04_compiler_abstraction_tool.md) · [practice](04_practice/04_compiler_abstraction_tool.toml) | `01_learning/04_compiler_abstraction_tool.md` | reviewed |
| 05 | [Assemble, compile, archive](01_learning/05_assemble_compile_archive.md) · [practice](04_practice/05_assemble_compile_archive.toml) | `01_learning/05_assemble_compile_archive.md` | reviewed |
| 06 | [Memory layout inventory to linker file](01_learning/06_memory_layout_inventory_to_linker_file.md) · [practice](04_practice/06_memory_layout_inventory_to_linker_file.toml) | `01_learning/06_memory_layout_inventory_to_linker_file.md` | reviewed |
| 07 | [Linker file anatomy](01_learning/07_linker_file_anatomy.md) · [practice](04_practice/07_linker_file_anatomy.toml) | `01_learning/07_linker_file_anatomy.md` | reviewed |
| 08 | [Section naming: core, partition, init class](01_learning/08_section_naming_core_partition_init_class.md) · [practice](04_practice/08_section_naming_core_partition_init_class.toml) | `01_learning/08_section_naming_core_partition_init_class.md` | reviewed |
| 09 | [Three-step link](01_learning/09_three_step_link.md) · [practice](04_practice/09_three_step_link.toml) | `01_learning/09_three_step_link.md` | reviewed |
| 10 | [Reading the map file](01_learning/10_reading_the_map_file.md) · [practice](04_practice/10_reading_the_map_file.toml) | `01_learning/10_reading_the_map_file.md` | reviewed |

## In the Reference Package
- About 6,600 compile entries; the compile stage takes about 19 minutes in a full build.
- The generated linker file (about 106,000 lines, about 2,750 of them with text) is in `_neogen/neobuild/module/build/`.
- Memory regions: reset vector, code and data-set flash areas, overlay RAM, shared RAM, per-core TCM, system RAM.
- Three compile groups: one assembly file (reset vectors), 6,551 C files, and 23 C files of the OS extensions built with the timing-tool switch; 6,575 objects in one flat folder.
- Every compiler-suite step goes through the Compiler Suite Abstraction Layer (generic `.opt` files in, vendor commands out, all logged in `build_cmds.log`).
- The flag authorisation list in `NeoTOOLCONF/ToolConfig/CompileGroups` covers 21 device types but not this one, so every project flag is reported as unauthorised and the build goes on.
- The RTA-OS kernel arrives as `RTAOS.a` from `corepost`; eight members are deleted before linking (`_reduced_rtaos.a`).
- `group.inv` becomes `rel_linker_cmd.lcf` (relocatable link), `locate.inv` becomes `prj_linker_cmd.lcf` (absolute link, 47 regions).
- About 112,000 objects are placed by measured access frequency (`neo_MemLay_Cfg_Relocation_LoCoMo.h`).
- The middle link step rewrites about 16,000 variable references in 2,779 functions to message copies (`gvared`, `neomsgcp_adaptrefs.txt`).
- Every memory region ends with a `_free` section, so the map shows the free space of each region directly.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
