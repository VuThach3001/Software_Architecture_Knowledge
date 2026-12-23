# Make / CMake

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package

## Overview
Dependency-driven builds and the generated file lists and option files that replace hand-written makefiles in large ECU builds.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ Building STM32 projects from scratch with cross platform tools like Make, CMake and arm-gcc compiler toolchain (YouTube Playlist)](https://www.youtube.com/playlist?list=PLEg2mgYz66IOcHRvvUDf9O1ZCGy58M1Bt)
  - [🎞️ How to CMake Good (YouTube Playlist)](https://youtube.com/playlist?list=PLK6MXr8gasrGmIiSuVQXpfFuE1uPT615s)
- 📝 Articles:
  - [📝 A Shallow Dive into GNU Make](https://interrupt.memfault.com/blog/gnu-make-guidelines)
  - [📝👶 The most thoroughly commented embedded CMakeLists file](https://dnedic.github.io/blog/the-most-thoroughly-commented-embedded-cmakelists/)
- 🔗 Links:
  - [🔗 CMake Tutorial](https://cmake.org/cmake/help/latest/guide/tutorial/index.html)
  - [🔗 A lightweight build and workflow tool for C/C++](https://github.com/randerson112/craft)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Targets, prerequisites and recipes
- Incremental builds from dependency files
- Generated file lists and option files
- Compiler-written dependency files (`-MMD -MP`) and order-only prerequisites
- Configure/generate (CMake) versus execute (Make, Ninja)
- Response and option files, compile groups

## Map
```mermaid
flowchart LR
    N01["Dependency driven builds"] --> N02["Generated file lists and option files"]
    N02 -.->|"specific"| W["Workspace and Build Pipeline"]
    N01 -.->|"specific"| W
```
*Note 01 explains why and when a step reruns; note 02 how large builds decide what goes into each step.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Dependency driven builds](01_learning/01_dependency_driven_builds.md) · [practice](04_practice/01_dependency_driven_builds.toml) | `01_learning/01_dependency_driven_builds.md` | reviewed |
| 02 | [Generated file lists and option files](01_learning/02_generated_file_lists_and_option_files.md) · [practice](04_practice/02_generated_file_lists_and_option_files.toml) | `01_learning/02_generated_file_lists_and_option_files.md` | reviewed |

## In the Reference Package
- The build framework keeps file groups (sources, includes, objects, dependencies) and option files under `_neogen/neobuild/filegroup` instead of makefiles.
- One Make-format dependency file per object (`_neogen/neobuild/filegroup/depends`, 6,577 files); searching these files shows how far one generated header reaches.
- File inventory `_neolog/neobuild/fileinfo.csv` (15,494 files with class and list), exclusions in `ignoreinfo.csv`; three compile groups, each a source list plus an option file; every tool call in `_neolog/neobuild/All_Commands.log`.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
