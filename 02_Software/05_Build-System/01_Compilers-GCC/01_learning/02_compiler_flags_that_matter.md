---
id: compilers-gcc-n-02-compiler-flags-that-matter
title: Compiler flags that matter
kind: concept
packages: [NeoCel, NeoTOOLCONF, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "7.1.3, 7.1.4" }
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.1" }
  code:
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/CompileGroups" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/opt" }
status: reviewed
---

# Cornell Notes

## Topic: Compiler flags that matter

### Cue Column
- Into which seven groups can almost every compiler flag be sorted?
- Which flags change the *meaning* of the program, and which only how it is checked or laid out?
- What do `-ffunction-sections`, `-fdata-sections` and `-fno-common` give an embedded build?
- Why is `-O2` not automatically "better" than `-O0` for an ECU, and what do `-Os`/`-Oz` trade?
- What do `-MMD -MP` and `-fstack-usage` write next to the object file?
- Why would a project keep a list of *authorised* flags?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    CMD["One compile command"] --> PRE["Preprocessor<br/>-I -D -U -include"]
    CMD --> LANG["Language<br/>-std=c99 -ffreestanding"]
    CMD --> TGT["Target<br/>-mcpu -mthumb -mfloat-abi"]
    CMD --> OPT["Optimisation<br/>-O0 … -O3, -Os, -Oz"]
    CMD --> LAY["Code layout<br/>-ffunction-sections -fdata-sections -fno-common"]
    CMD --> DIAG["Diagnostics<br/>-Wall -Wextra -Werror=…"]
    CMD --> OUT["Side outputs<br/>-g -MMD -MP -fstack-usage"]
```
*Seven groups. Preprocessor, language, target and optimisation flags change the generated code; layout flags change where it goes; diagnostics and side outputs change only what you learn about it.*

A compiler has hundreds of options, but an embedded project lives on a few dozen, and they
fall into seven groups. The GCC manual documents them chapter by chapter (*Preprocessor
Options*, *C Dialect Options*, *ARM Options*, *Optimize Options*, *Code Gen Options*,
*Warning Options*, *Debugging Options*); Clang accepts nearly the same spellings.

**Preprocessor.** `-I` (include path, searched in order) and `-D` (macros) decide what the
compiler sees at all — see [note 01](01_compile_pipeline_preprocess_to_object.md). In an
AUTOSAR build this is where `Compiler_Cfg.h` and the MemMap headers come in
(SWS_CompilerAbstraction 7.1.3, 7.1.4).

**Language.** `-std=c99` fixes the dialect; `-ffreestanding` says there is no hosted C
library, so the compiler stops treating standard functions such as `printf` as built-ins it
may rewrite. GCC still expects `memcpy`, `memmove`, `memset` and `memcmp` to exist, even
in freestanding code.

**Target.** `-mcpu=cortex-r52` selects the instruction set and scheduling model, `-mthumb`
the compact Thumb encoding, `-mfloat-abi=hard` (with the matching FPU option) passes
floating-point values in FPU registers. Objects built with different float ABIs cannot be
linked together — a classic link error after a flag change.

**Optimisation.** `-O0` translates line by line (easy to debug, large and slow), `-O2`
optimises without trading size for speed, `-O3` adds more aggressive inlining and loop
optimisation (GCC 12 and later already vectorise cheap loops at `-O2`), `-Os` (and `-Oz` in Clang and GCC 12+) optimise for size. Higher levels
expose undefined behaviour that "worked" at `-O0`, and they change timing — so an ECU
fixes one level for release builds and tests exactly that.

**Code layout.** `-ffunction-sections -fdata-sections` put each function and each object
into its own section, so the linker can place or drop them one by one (`--gc-sections`).
`-fno-common` (the default since GCC 10) makes two tentative definitions of the same global
a link error instead of silently merging them.

**Diagnostics.** `-Wall -Wextra` plus a few targeted ones (`-Wundef` for an undefined
macro in `#if`, `-Wshadow`, `-Wimplicit-int`) catch real bugs; `-Werror=<warning>` turns
selected warnings into errors without making the whole build fragile.

**Side outputs.** `-g` adds DWARF debug information (it does not change the code);
`-MMD -MP` write a `.d` dependency file so the build tool knows which headers a unit used;
`-fstack-usage` writes a `.su` file with each function's stack frame, the raw material for
a worst-case stack analysis.

> [!WARNING]
> Flags of the first four groups change the binary. Changing one of them for a single
> file (to "fix" a warning or a timing problem) creates an image that was never tested as
> a whole — this is why projects freeze them.

#### 2. In the Reference Package
The reference package uses a commercial Green Hills compiler for Arm and never writes a
compiler command by hand. Each **compile group** — project C, OS C, assembly — has an
options file in `_neogen/neobuild/filegroup/compiler/opt/` with *generic* keys (language standard
`c99`, debug on, CPU type, stack-usage output on, include folders, extra and removed flags);
a compiler-abstraction tool turns them into the real command. Extra flags are checked
against an authorisation list in `NeoTOOLCONF/ToolConfig/CompileGroups`; a flag that is not
on it is reported (`not found in authorized add flag list`) — a project-level guard for
the warning above.

The effective command uses the vendor's spellings: `-c99`, `-cpu=cortexr52 -thumb`,
`-Omax`, `-g -dwarf2`, one section per function and per data object
(`-individual_function_sections`, `-individual_data_sections` and variants), `--no_commons`,
`--no_vla`, warnings such as `-Wundef -Wshadow -Wimplicit-int`, and several diagnostics
raised to errors by number (`--diag_error=…`). The full story is in
[Compiler and Linker](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/README.md);
how the 6,551 compiles fit into the build, in
[Build stages in order](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md).

#### 3. Worked Example
A self-written GCC command for one unit of an ECU-like project, grouped like the diagram:

```sh
arm-none-eabi-gcc -c src/app.c -o build/obj/app.o \
  -I build/gen/rte -I build/gen/memmap -I include -DCORE_R52 \
  -std=c99 -ffreestanding \
  -mcpu=cortex-r52 -mthumb \
  -O2 \
  -ffunction-sections -fdata-sections -fno-common \
  -Wall -Wextra -Wundef -Wshadow -Werror=implicit-function-declaration \
  -g -MMD -MP -fstack-usage
```

After it runs, `build/obj/` holds `app.o`, `app.d` (the headers it read — feed it back to
Make or Ninja) and `app.su` (one line per function: name, bytes of stack, `static` or
`dynamic`). Rebuilding with `-O0` instead of `-O2` and comparing `size app.o` and the
`.su` file shows the cost of debuggability in code size and stack — numbers worth knowing
before choosing a level for release.

#### 4. Elsewhere
| Concern | GCC / Clang | Green Hills (as in the reference package) | Arm Compiler 6 (armclang) |
|---------|-------------|--------------------------------------------|---------------------------|
| Dialect | `-std=c99` | `-c99` | `-std=c99` |
| CPU | `-mcpu=cortex-r52 -mthumb` | `-cpu=cortexr52 -thumb` | `--target=arm-arm-none-eabi -mcpu=cortex-r52 -mthumb` |
| Optimisation | `-O2`, `-Os`, `-Oz` | `-Ogeneral`, `-Omax`, size variants (to verify) | `-O2`, `-Os`, `-Oz` |
| One section per object | `-ffunction-sections -fdata-sections` | `-individual_function_sections`, `-individual_data_sections` | sections per function by default (to verify) |
| No common symbols | `-fno-common` | `--no_commons` | `-fno-common` |
| Warning → error | `-Werror=<name>` | `--diag_error=<number>` | `-Werror=<name>` |
| Debug info | `-g` (DWARF) | `-g -dwarf2` | `-g` |

**Related**
- [The compile pipeline](01_compile_pipeline_preprocess_to_object.md) · [Linker and linker scripts](03_linker_and_linker_scripts.md) · [Commercial vs GCC/LLVM compilers](05_commercial_vs_gcc_llvm_compilers.md)
- Specific: [Compiler and Linker](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/README.md) · [Build logs and failure triage](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
