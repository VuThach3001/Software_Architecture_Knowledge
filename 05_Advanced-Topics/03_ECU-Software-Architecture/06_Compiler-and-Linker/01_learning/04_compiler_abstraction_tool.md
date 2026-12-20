---
id: ecu-compiler-and-linker-n-04-compiler-abstraction-tool
title: Compiler abstraction tool
kind: tool
packages: [NeoCel, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "7.1, 7.1.3, 7.1.6" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/opt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/opt" }
    - { package: logs, path: "_neolog/neobuild/module/build/neocompabs_itf_version_check.log" }
    - { package: logs, path: "_neolog/neobuild/module/build/neocompabs_saturation_check.log" }
    - { package: logs, path: "_neolog/neobuild/module/build/build_cmds.log" }
    - { package: NeoCel, path: "NeoCel/Compiler" }
status: reviewed
---

# Cornell Notes

## Topic: Compiler abstraction tool

### Cue Column
- What is the difference between AUTOSAR's compiler abstraction and the reference package's compiler-abstraction *tool*?
- What goes into the tool, and what comes out of one call?
- Which eleven tasks does the tool perform during one build?
- What does it check before the first file is compiled?
- Where can you see the exact command the tool gave the compiler?
- What would a change of compiler require in the tool's input — and what would it not require?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph SRC["Inside the C sources"]
        CH["Compiler.h macros<br/>FUNC, P2VAR, INLINE"]
        MM["MemMap pragmas<br/>section names"]
    end
    subgraph BLD["Around the compiler call"]
        OPT["Generic options<br/>debug, cpu type, add flags"] --> TOOL["Abstraction tool"]
        TOOL --> CMD["Vendor command line"]
    end
    SRC -.->|"compiled by"| CMD
```
*Two layers of compiler independence: macros and pragmas hide the compiler inside the code; a tool hides it from the build system.*

AUTOSAR's **compiler abstraction** works inside the source: `Compiler.h` and `Compiler_Cfg.h`
provide macros such as `FUNC` and `P2VAR` so that BSW code can be written once and keep
memory and pointer classes apart on targets that need them (SWS_CompilerAbstraction 7.1,
contents of `Compiler.h` in 7.1.3). It asks for one abstraction per compiler and platform
(SWS_COMPILER_00003) and proposes that the integrator assembles the compiler configuration
from the suppliers' parts (7.1.6). The standard says nothing about the *build side*: which
program to run, with which options, in which order. A product line that builds the same
packages for several devices and compilers therefore needs a second layer — a tool that
takes generic options and writes the vendor's command. The general idea is described in
[Compiler abstraction](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/03_compiler_abstraction.md);
on this 32-bit target with one flat address space the macros of `Compiler.h` expand to plain
C, so the second layer does the real work.

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant A as Build action
    participant T as Abstraction tool
    participant C as ccarm / ax / gvared / gsrec
    participant L as Logs
    A->>T: neocompabs.cmd --optionsfile group.opt --cs_home selector
    T->>T: read generic keys, check add/del flags
    T->>L: NEOCOMPABS-WARNING lines (unauthorised flags)
    T->>T: build vendor command, write .mak
    loop every source, 8 threads
        T->>C: ccarm … file.c -o file.o
        C-->>T: diagnostics
        T->>L: command to build_cmds.log
    end
    T->>L: group .log and .ulf, CompilerSuite.ulf
    T-->>A: "successfully finished task …"
```
*One call of the tool: options file in, commands out, everything logged; the build action only sees the final status line.*

##### What it is
The tool calls itself the **Compiler Suite Abstraction Layer** (NEOCOMPABS), version 3.18.1,
installed as a pinned tool next to the compiler. Every compiler-suite step of the software
build goes through it: build actions call `neocompabs.cmd` with an options file, a compatibility
mode and a "compiler home" selector that names which installed compiler to use. It reports
"Running with 2 thread per core, 8 threads in total" — the machine's four cores times two.

##### Eleven tasks
Every options file starts with `--task`. One full build runs these:

| Task | Action | Options file |
|---|---|---|
| `assemble_s_files` | `build.compile.assemble` | `_neogen/neobuild/filegroup/compiler/opt/_prj_s_compilegroup.opt` |
| `versioncheck` | `build.compile.precompile` | `…/module/build/opt/neocompabs_itf_version_check.opt` |
| `ppc_sat_instruction_check` | `build.compile.precompile` | `…/neocompabs_saturation_check.opt` |
| `compile_c_files` (×2) | `build.compile.compile` | two C-group `.opt` files |
| `archive` (×3) | `build.compile.libgen` | `_neogen/neobuild/filegroup/linker/opt/*.opt` |
| `preprocess_relocatable_inv`, `preprocess_absolute_inv` | `build.link.linkerpreproc` | `…/module/build/opt/preprocessor_*.opt` |
| `gen_relocatable_elf` | `build.link.linker.relocatable` | `…/linker_gen_relocatable_elf.opt` |
| `msgcopy` | `build.link.linker.vared` | `…/msgcopy.opt` |
| `gen_absolute_elf` | `build.link.linker.absolute` | `…/linker_gen_absolute_elf.opt` |
| `createhex` | `build.link.hexgen` | `…/createhex.opt` |

A twelfth task, `create_c_temp_files`, exists in the authorisation list; the tool's user
guide describes it as `compile_c_files` that also keeps the preprocessed (`.i`), assembly
(`.s`) and listing (`.lst`) files. That it backs the special target that compiles one file to
temporaries ([Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md))
is likely but not shown in this build (to verify).

##### Generic keys in, vendor flags out
| Generic key in `.opt` | Becomes in the Green Hills command |
|---|---|
| `--c_standard c99` | `-c99` |
| `--debug y` | `-g -dwarf2 -dwarf_only` |
| `--cpu_type <device type>` | `-cpu=cortexr52 -thumb -thumb_lib -fsingle -DCORE_R52` and the device's fixed profile |
| `--incl_dirs a b …` | `-I- -Ia -Ib …` |
| `--dep_dir d` | `-MD -MF d/<stem>_depend.mak` |
| `--gliwa_t1 y` | one extra trace macro |
| `--add_flags` / `--del_flags` | appended / removed after the authorisation check |
| `--write_tool_cmd f.mak` | writes `COMPILER_DIR` and `COMPILER_FLAGS` as a makefile fragment |

The fixed profile — more than 50 of the 70 flags ([note 02](02_compiler_flags_explained.md)) —
is not in any project file; it is built into the tool's program code (its Green Hills Arm
compiler class in the tool's Java archive contains the flag strings). For a link, the tool adds the linker file, the object list
file, the map name and the output, and for `createhex` it runs three programs in a row:
the vendor converter, GNU `objcopy` and a compare.

##### Checks before compiling
`build.compile.precompile` runs two checks. `versioncheck` confirms that the tool speaks
interface version 20, the one the build framework expects (`neocompabs_itf_version_check.log`).
`ppc_sat_instruction_check` is given the eight prebuilt archives listed in
`_neogen/neobuild/module/build/sat_check_obj_lib.lst` (six timing-tool libraries, two customer-shared
libraries) — code the tool did not compile itself. Its user guide describes a search for
saturation instructions that is valid only for four PowerPC device types; for this Arm device
the log shows nothing but the success line, so the check is effectively a pass-through here.

##### What it logs
| File | Content |
|---|---|
| `_neolog/neobuild/module/build/build_cmds.log` | Every command, one block per file: 13,176 non-empty lines, 12 MB |
| `_neolog/neobuild/module/build/CompilerSuite.ulf` | All messages of all tasks in a structured log format, 79 MB |
| `_neolog/neobuild/filegroup/compiler/groups/<group>.log` | Diagnostics of one compile group |
| `_neolog/neobuild/module/build/<task>.log` | One per link-side task |

> [!TIP]
> To reproduce a single compile by hand, take its block from `build_cmds.log` — it holds the
> full driver path, all flags and the exact include order. The `.mak` file has the same flags
> without the per-file parts.

#### 3. Worked Example
**What a compiler change would touch.** Suppose the platform moved the device to another
compiler suite.

- **Not touched:** the groups' `.opt` files (`--c_standard`, `--debug`, `--incl_dirs`,
  `--cpu_type` stay generic), the source lists, the build actions.
- **Touched in the tool:** a new profile for the device and compiler, new mappings of the
  generic keys, new link and archive tasks, a new hex converter.
- **Touched in the project:** the add flags (`-u neo_Main_Core0` might be spelt differently),
  the linker inventories' syntax (the memory-layout package already keeps per-compiler static
  linker headers for Green Hills, HighTec and Tasking), every MemMap pragma, the OS target
  port, and the prebuilt libraries.

So the tool removes the *command line* from the project, but not the linker file and the
pragmas — the expensive part of a compiler change, as the general note argues.

#### 4. Elsewhere
| Need | Reference package | Open-source counterpart |
|---|---|---|
| Generic options → vendor flags | NEOCOMPABS `.opt` files | CMake toolchain file + compiler-id generator expressions |
| Compiler selection | "compiler home" selector | `CMAKE_C_COMPILER`, Bazel toolchain resolution |
| Command logging | `build_cmds.log` | `compile_commands.json`, `ninja -t commands` |
| Parallel compile | 8 threads inside the tool | `ninja -j`, `make -j` |
| Pre-flight tool check | `versioncheck` | `cmake_minimum_required`, toolchain version checks |

**Related**
- [Compiler suite and target options](01_compiler_suite_and_target_options.md) · [Compile groups and flag authorisation](03_compile_groups_and_flag_authorisation.md) · [Three-step link](09_three_step_link.md)
- [Project tool pinning](../../02_Workspace-and-Build-Pipeline/01_learning/07_project_tool_pinning.md)
- General: [Compiler abstraction](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/03_compiler_abstraction.md) · [Commercial vs GCC/LLVM compilers](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/05_commercial_vs_gcc_llvm_compilers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
