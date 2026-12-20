---
id: compilers-gcc-n-01-compile-pipeline-preprocess-to-object
title: The compile pipeline, from preprocessor to object file
kind: concept
packages: [NeoCel]
sources:
  spec:
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "7.1, 8.2" }
    - { release: R19-11, document: SWS_MemoryMapping }
    - { release: R19-11, document: TR_Methodology, section: "2.7" }
  code:
    - { package: NeoCel, path: "NeoCel", symbols: [FUNC, P2VAR, P2CONST] }
status: reviewed
---

# Cornell Notes

## Topic: The compile pipeline, from preprocessor to object file

### Cue Column
- What exactly is a *translation unit*, and why does the compiler only ever see one at a time?
- Which step resolves `#include` and macros, and what does it hand on?
- What does the compiler proper produce, and what does the assembler add?
- What three kinds of information does an object file carry besides machine code?
- Why does an embedded build ask for one section per function and per data object?
- Where do AUTOSAR's compiler-abstraction macros and memory-mapping headers take effect in this pipeline?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    SRC["blink.c<br/>one source file"] --> PP["1 · Preprocess<br/>cc -E"]
    subgraph AR["AUTOSAR headers, expanded in step 1"]
        direction TB
        CH["Compiler.h · Compiler_Cfg.h<br/>FUNC, P2VAR, …"]
        MM["Module_MemMap.h<br/>START_SEC / STOP_SEC"]
        ST["Std_Types.h"]
    end
    AR -->|"macros → keywords,<br/>section pragmas"| PP
    PP -->|"blink.i"| CC["2 · Compile<br/>cc -S"]
    CC -->|"blink.s"| AS["3 · Assemble<br/>cc -c"]
    AS --> OBJ[("blink.o<br/>sections · symbols · relocations")]
    OBJ -.->|"later, with all other objects"| LD["Linker"]
    classDef hdr fill:#eef4ff,stroke:#4a72b0
    class CH,MM,ST hdr
```
*Three steps per translation unit. The AUTOSAR headers do all their work in step 1: after preprocessing, the compiler sees only ordinary C with compiler keywords and section pragmas.*

**One file at a time.** A C compiler never sees a whole program. It sees one
*translation unit*: a `.c` file plus everything its `#include`s pull in. Each unit
is turned into one object file, and only the linker, at the very end, puts the
objects together. This is why a header must declare everything a unit uses, why a
missing declaration is reported by the compiler (since C99 there are no implicit
declarations; GCC 14 and recent Clang make it an error) but a missing definition only by
the linker, and
why a build of thousands of files can run in parallel.

**Step 1 — preprocessing.** The preprocessor is a text processor. It copies the
contents of every `#include`d header in place, expands macros, evaluates `#if`/`#ifdef`
and drops what is switched off, and removes comments. Its output is plain C with no
directives left (except line markers that tell the compiler where each line came from).
Two things decide what it produces: the **include path** (the ordered list of folders
searched for headers, `-I`) and the **predefined macros** (`-D`). Change either and the
same `.c` file becomes different C — that is how one source serves many variants.

**Step 2 — compilation proper.** The compiler parses that C, checks types, optimises
and emits **assembly** for the target instruction set. This is where the language
standard (`-std=c99` or a vendor equivalent), warnings and the optimisation level act,
and where target options choose the CPU, the instruction set (Arm or Thumb) and the
floating-point unit.

**Step 3 — assembly.** The assembler turns assembly into an **object file** (on Arm,
ELF). Besides machine code an object file holds:

- **sections** — named blocks such as `.text` (code), `.rodata` (constants),
  `.data` (initialised variables) and `.bss` (zero-initialised variables);
- a **symbol table** — the functions and variables it defines and those it only
  references;
- **relocations** — the places whose final address is unknown until link time.

Most toolchains run all three steps from one command (`cc -c file.c`), but each step
can be stopped and inspected (`-E`, `-S`, `-c`).

![The compile pipeline, step by step: a C file and the AUTOSAR headers through preprocess, compile and assemble to an object file](assets/01_compile_pipeline_preprocess_to_object-compile-chain.svg)

*Animated: each box lights up in turn and the dot follows the unit. Note where the AUTOSAR header box lights up — together with step 1, never later.*

**Sections are the hand-off to the linker.** By default a compiler puts all functions
of a unit in one `.text` section. Asking for **one section per function and per data
object** lets the linker drop what nobody calls and place each object exactly where a
linker script says — essential when code must go to specific flash areas, data to
specific RAM, and calibration data to its own block. A `#pragma` or attribute can also
name the section of a single object explicitly.

**What AUTOSAR adds.** AUTOSAR does not change the pipeline; it standardises how
portable code talks to it:

- *Compiler abstraction* (`Compiler.h`): macros such as `FUNC(rettype, memclass)` and
  `P2VAR(type, memclass, ptrclass)` wrap declarations so that compiler-specific keywords
  (near/far pointers, memory qualifiers) live in one header instead of in every module
  (SWS_CompilerAbstraction 7.1, 8.2).
- *Memory mapping* (`<Module>_MemMap.h`): a module brackets its code and data with
  `#define <MIP>_START_SEC_<…>` / `#include "<Module>_MemMap.h"` and the matching
  `_STOP_SEC_`; the integrator's MemMap header turns each pair into the compiler's
  section pragma (SWS_MemoryMapping). Both act in **step 1**, before the compiler runs.

#### 2. In the Reference Package
The reference package runs this pipeline about 6,600 times per full build (one entry
per translation unit), with a commercial compiler for Arm (Green Hills) in C99 mode,
maximum optimisation, Thumb code for the Cortex-R52 cores, and one section per
function and per data object (`-c99`, `-Omax`, `-thumb`, `-cpu=cortexr52`,
`-individual_function_sections`, `-individual_data_sections` in the generated command).
`Compiler.h`, `Platform_Types.h` and `Std_Types.h` are generated into `_neoout` from Xpand
templates of the `NeoCel` package, which also holds the MemMap pragma templates; the MemMap
headers themselves are generated (269 in `_neogen/neobuild/filegroup/includes/armemmap`, more in
`…/neortecfggen`). The include path is not
hand-written: the build framework assembles it from generated file groups.
The full story — stages, flags, file groups, archives and the three-step link — is in
`05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline`
(note 01) and `…/06_Compiler-and-Linker`.

#### 3. Worked Example
A self-written unit `blink.c` with one function and one constant, stopped after each step:

```sh
cc -E blink.c -o blink.i    # 1: preprocessed C, no directives left
cc -S blink.i -o blink.s    # 2: assembly for the target
cc -c blink.s -o blink.o    # 3: ELF object
readelf -S blink.o          # sections: .text, .rodata, ...
nm blink.o                  # symbols: T = defined code, U = undefined reference
```

Compiling again with `-ffunction-sections -fdata-sections` and re-running `readelf -S`
shows `.text.blink_toggle` and `.rodata.blink_period` instead of one `.text`: each
object now has its own section that a linker script can place or drop.

#### 4. Elsewhere
- **GCC / Clang (Arm):** `-std=c99`, `-mcpu=cortex-r52 -mthumb`, `-O2`/`-Os`,
  `-ffunction-sections -fdata-sections`, and `--gc-sections` at link time.
- **Arm Compiler (armclang), IAR, TASKING, Green Hills:** the same three steps and a link; flag
  names differ, and section placement uses their own pragmas or attributes — which is
  exactly what AUTOSAR's MemMap headers hide from the module code.
- An open AUTOSAR-style platform keeps `Compiler.h` and `MemMap.h` and only rewrites
  their contents for the new compiler.

### Summary Section
<!-- Written by me, from memory, after practising. -->
