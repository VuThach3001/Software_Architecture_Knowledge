# C

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package

## Overview
C99 as used in safety-related ECU software: fixed-width types, qualifiers, memory sections, macro layers and the coding rules that keep thousands of files portable, analysable and generator-friendly.

## Learning Resources
- 📘 Books:
  - [📘💎 The C Programming Language -  Brian W. Kernighan, Dennis M. Ritchie](https://www.amazon.com/dp/0131103628?ref_=cm_sw_r_cp_ud_dp_KRZ8M1WTXWVG0HMSRBXA)
- 🎞️ Videos:
  - [🎞️👶 Microchip University - Syntax And Structure of C - Simply C](https://mu.microchip.com/syntax-and-structure-of-c)
  - [🎞️💎 Microchip University - Advanced C Programming](https://mu.microchip.com/advanced-c-programming)
  - [🎞️💎 Microchip University - Advanced Embedded C Tips, Tricks, and Cautions](https://mu.microchip.com/advanced-embedded-c-tips-tricks-and-cautions)
  - [🎞️💎 Microchip University - C Programming: Linked List Data Structures](https://mu.microchip.com/c-programming-linked-list-data-structures)
  - [🎞️💎 Microchip University - C Programming Callbacks](https://mu.microchip.com/c-programming-callbacks)
  - [🎞️👶 C Programming for Beginners | Full Course](https://www.youtube.com/watch?v=ssJY5MDLjlo)
  - [🎞️ C Programming Tutorials (YouTube Playlist)](https://www.youtube.com/playlist?list=PLA1FTfKBAEX4hblYoH6mnq0zsie2w6Wif)
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_PlatformTypes.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_StandardTypes.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_CompilerAbstraction.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_MemoryMapping.pdf` — Memory (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- AUTOSAR platform and standard types (`uint8`, `sint16`, `boolean`, `Std_ReturnType`)
- `volatile` and `const` for registers, calibration data and shared data
- Memory sections through `<Module>_MemMap.h` and compiler pragmas
- Compiler-abstraction macros (`FUNC`, `P2VAR`, `P2CONST`, `CONST`)
- Header roles: public, interface, protected, private, configuration, types
- Fixed-point arithmetic and scaling of physical values
- `static inline` helpers and macros in generated code
- MISRA C subset and strict compiler diagnostics

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Fixed width and platform types | `01_learning/01_fixed_width_and_platform_types.md` | planned |
| 02 | Volatile const and qualifiers | `01_learning/02_volatile_const_and_qualifiers.md` | planned |
| 03 | Sections and pragmas | `01_learning/03_sections_and_pragmas.md` | planned |
| 04 | Macro layers and compiler abstraction | `01_learning/04_macro_layers_and_compiler_abstraction.md` | planned |
| 05 | Header roles and include hubs | `01_learning/05_header_roles_and_include_hubs.md` | planned |
| 06 | Fixed point arithmetic | `01_learning/06_fixed_point_arithmetic.md` | planned |
| 07 | Inline and static functions | `01_learning/07_inline_and_static_functions.md` | planned |
| 08 | C99 subset and coding rules | `01_learning/08_c99_subset_and_coding_rules.md` | planned |

## In the Reference Package
- Compiled as C99 (`-c99`) with strict warnings (`-Wundef`, `-Wshadow`) and unknown pragmas treated as errors.
- Base types, compiler abstraction and MemMap templates come from the `NeoCel` package.
- Application components use header suffix roles: `_pub.h` (process prototypes), `_inf.h` (include hub), `_prot.h` (protected constants), `_priv.h` (private data); generated `_msg.h` and `_dat.h` are added by the build.
- Model-generated C relies on runtime macros from `NeoCdGen` and math from `NeoSrvLibs`.
- Package pages: [NeoCel](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoCdGen](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/18_Software-and-Tool-Configuration/), [NeoSrvLibs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/17_AUTOSAR-Libraries/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
