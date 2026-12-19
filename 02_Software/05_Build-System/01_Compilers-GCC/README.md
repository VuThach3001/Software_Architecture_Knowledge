# Compilers / GCC

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package

## Overview
The compiler and linker pipeline (preprocess, compile, assemble, archive, link) and the flags and linker scripts that place code into an ECU memory map.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
  - [📝 GCC and Make - Compiling, Linking and Building C/C++ Applications](https://www3.ntu.edu.sg/home/ehchua/programming/cpp/gcc_make.html)
  - [📝 The Best and Worst GCC Compiler Flags For Embedded](https://interrupt.memfault.com/blog/best-and-worst-gcc-clang-compiler-flags)
  - [📝 From Zero to main(): Demystifying Firmware Linker Scripts](https://interrupt.memfault.com/blog/how-to-write-linker-scripts-for-firmware)
  - [📝 Bare Metal - From zero to blink](https://www.linuxembedded.fr/2021/02/bare-metal-from-zero-to-blink)
- 🔗 Links:
  - [🔗 Keil MDK & µVision](https://www.keil.com/)
  - [🔗 IAR Embedded Workbench](https://www.iar.com)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_CompilerAbstraction.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_MemoryMapping.pdf` — Memory (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Preprocessing, compilation, assembly, linking
- Object files, archives, ELF, map, hex
- Optimisation and section flags
- Linker scripts and memory regions
- Commercial compilers versus GCC/LLVM

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [The compile pipeline, from preprocessor to object file](01_learning/01_compile_pipeline_preprocess_to_object.md) · [practice](04_practice/01_compile_pipeline_preprocess_to_object.toml) | `01_learning/01_compile_pipeline_preprocess_to_object.md` | draft |
| 02 | Compiler flags that matter | `01_learning/02_compiler_flags_that_matter.md` | planned |
| 03 | Linker and linker scripts | `01_learning/03_linker_and_linker_scripts.md` | planned |
| 04 | Object archive ELF map hex | `01_learning/04_object_archive_elf_map_hex.md` | planned |
| 05 | Commercial vs GCC LLVM compilers | `01_learning/05_commercial_vs_gcc_llvm_compilers.md` | planned |

## In the Reference Package
- A commercial Green Hills compiler for Arm (C99, `-Omax`, one section per function and per data object) is called through a compiler-abstraction tool.
- Linking runs in three steps (relocatable → variable reduction → absolute) and produces the ELF, map and hex.
- See `05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker`.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
