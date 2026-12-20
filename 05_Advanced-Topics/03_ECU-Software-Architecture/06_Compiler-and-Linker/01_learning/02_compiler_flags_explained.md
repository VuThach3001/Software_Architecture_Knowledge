---
id: ecu-compiler-and-linker-n-02-compiler-flags-explained
title: Compiler flags explained
kind: concept
packages: [generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.1.3" }
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "7.1" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
    - { package: logs, path: "_neolog/neobuild/module/build/build_cmds.log" }
    - { package: logs, path: "_neolog/neobuild/filegroup/compiler/groups/_prj_c_compilegroup.log" }
    - { package: logs, path: "_neolog/neobuild/parameter.log" }
status: reviewed
---

# Cornell Notes

## Topic: Compiler flags explained

### Cue Column
- Into which groups can the 88 words of one compile command be sorted?
- Which flags change the generated code, and which only add checks or information?
- What do `-split_data_sections_by_alignment` and `-individual_section_name_extra_dot` do to a section name?
- Why are some diagnostics raised to errors by number?
- Which flags make two builds of the same sources produce the same objects?
- Which flags come from the project, and which from the build tooling?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    CMD["One compile command"] --> L["Language<br/>what C is accepted"]
    CMD --> T["Target<br/>which core"]
    CMD --> O["Optimisation<br/>how hard to transform"]
    CMD --> S["Sections<br/>how code and data are split"]
    CMD --> D["Diagnostics<br/>what is reported or fatal"]
    CMD --> G["Debug and reproducibility"]
    CMD --> I["Inputs and outputs<br/>paths, dependencies"]
```
*Seven questions a compile command answers; every flag belongs to one of them.*

A compiler command line looks like noise until its flags are sorted by the question they
answer. The general sorting — language, target, optimisation, sections, diagnostics, debug,
inputs/outputs — and the GCC spellings are in
[Compilers / GCC, note 02](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/02_compiler_flags_that_matter.md).
For an AUTOSAR ECU the **section** flags matter most: memory mapping puts every variable
and function into a named section chosen by its keyword (SWS_MemoryMapping 7.2.1.3), and
only a compiler that keeps those names, and gives every object its own section, lets the
linker file place each one. This note reads the reference package's real command with that
lens; the target options are in [note 01](01_compiler_suite_and_target_options.md).

#### 2. In the Reference Package
Every C file is compiled with the same command, 88 words long — 70 flags plus the driver,
ten include-folder words (`-I-` and nine folders) and seven words for paths (source,
object, dependency file, object folder and the path mapping of `-remap_dwarf_path`). It is written once per compile group into
`_neogen/neobuild/filegroup/compiler/mak/<group>_tool_cmd.mak` and every call is logged in
`_neolog/neobuild/module/build/build_cmds.log`. Sorted:

```mermaid
pie showData
    title Flags of one compile command, by group
    "Diagnostics" : 20
    "Debug, map, reproducibility" : 17
    "Sections" : 8
    "Language" : 6
    "Project flags" : 6
    "Target" : 5
    "Layout" : 3
    "Optimisation" : 3
    "Other" : 2
```
*Own count of the 70 flags of one command (paths, include folders and file names left out): diagnostics, debug information and section control are two thirds of it; optimisation is three flags.*

##### Code-generation flags
| Group | Flags | What they do |
|---|---|---|
| Language | `-c99`, `--no_vla`, `--gnu_asm`, `-Dasm=__asm__`, `-preprocess_assembly_files`, `-nostartfiles` | C99; variable-length arrays forbidden; GNU-style inline assembly accepted; no compiler start-up code (the project has its own reset vectors) |
| Optimisation | `-Ogeneral`, `-Omax`, `-Xgvared` | `-Ogeneral` picks the strategy that improves size and speed alike; `-Omax` makes the compiler pursue that strategy as hard as it can, regardless of compile time; `-Xgvared` switches off optimisations that are unsafe for the reference editor of the middle link step ([note 09](09_three_step_link.md)) |
| Layout | `-align8`, `-no_misalign_pack`, `--no_commons` | 8-byte objects and the stack of non-leaf functions on 8-byte boundaries; the target is treated as unable to access misaligned data, so packed members get extra code; every tentative definition gets real storage instead of a common block |

##### Section flags
Six `-individual_…_sections` flags give *every* function and data object its own section,
including those placed by a `#pragma` or an `__attribute__`. Two more shape the name:
`-split_data_sections_by_alignment` adds the object's alignment, and
`-individual_section_name_extra_dot` puts two dots between section and symbol. A variable
without a MemMap section therefore lands in a section such as `.bss.a1..BswM_Prv_ctrInterrupt_u8`
(1-byte aligned, zero-initialised); one inside a MemMap block gets the pragma's name
followed by `..` and the symbol. The linker file can then pick objects by alignment
(largest first, to waste no padding) and by name ([note 08](08_section_naming_core_partition_init_class.md)).

##### Diagnostic flags
- Warnings switched on: `-Wundef` (an undefined macro in `#if`), `-Wimplicit-int`, `-Wshadow`.
- Promoted to errors by number: four compiler diagnostics and one linker diagnostic. In the
  compiler's diagnostics reference they are 193 (an undefined macro in `#if` counts as zero),
  940 (missing `return` at the end of a non-void function), 1056 (returning a pointer to a
  local variable), 223 (a function declared implicitly) and, for the linker, 283 (a section
  the section map does not include is appended after the last section). Three more are set
  to warning level (`--diag_warning=…`): 549 (variable used before its value is set), 1980
  (not enough initialisers) and 2003 (a cast to a pointer with stricter alignment).
- Pragmas checked strictly: an unknown or malformed `#pragma` is an error
  (`--unknown_pragma_errors`, `--incorrect_pragma_errors`) — essential when placement
  depends on `#pragma ghs section`, because a typo would otherwise silently leave the object
  in a default section.
- Cross-module checks: `-globalcheck=normal`, `-globalcheck_qualifiers` and
  `-argcheck=normal` let the linker compare how a global is declared in different files;
  that is why the final link reports four "bad argument types for function" warnings.
- Output format: `--brief_diagnostics`, `--no_wrap_diagnostics`, `--diagnostic_header_trace`
  keep each message on one line with the include chain — easier for log tools.

##### Debug, map and reproducibility
`-g -dwarf2 -dwarf_only` writes DWARF 2 debug information only; `-retainlocals` keeps local
symbols. `-map -Man -Ml -Mx -Ms -keepmap -mapfile_type=3` are link-time options that shape
the map file (sorted symbol lists, locals, cross reference; [note 10](10_reading_the_map_file.md)).
Three flags make objects independent of where and when they were built:
`-dbg_source_root=.`, `-remap_dwarf_path` (debug paths relative to the workspace root) and
`--canonical_xof_time` (a dummy value instead of the compile time in the begin- and
end-of-file debug symbols). `-X5261` adds a `.debug_control_flow` section (blocks and their
successors) to the DWARF output; the final map shows it at 2.8 MB. Meanings from the
Green Hills build manual and its supplement in the compiler's `manuals` folder.

##### Project flags
Only five words come from the project's build parameters (`COMPILER_ADD_FLAGS` in
`_neolog/neobuild/parameter.log`): four `-D` macros that redirect a few legacy header names to
`system.h` and `dsm.h`, and `-fNaN_cmp_unordered` (C comparisons with a NaN operand
handled as unordered, at some cost in speed; off by default), which the fixed profile also
contains, so it appears twice. Everything else is the tooling's fixed profile
for this device and compiler ([note 04](04_compiler_abstraction_tool.md)).

> [!WARNING]
> The prj compile-group log holds about 29,800 warning lines for 6,551 files. The top
> numbers are #301, #1 (last line without newline) and #47 (incompatible macro
> redefinition). With that much noise, a new warning is invisible — which is why the
> important ones are promoted to errors by number.

#### 3. Worked Example
**From declaration to section name.** Two objects in one file, compiled with the flags above:

```c
static uint8 ctr_u8;                  /* no MemMap block            */

#define XYZ_START_SEC_VAR_POWER_ON_CLEARED_32
#include "Xyz_MemMap.h"               /* pragma: section .bss.PORST.a4 */
static uint32 lastReset_u32;
#define XYZ_STOP_SEC_VAR_POWER_ON_CLEARED_32
#include "Xyz_MemMap.h"
```

- `ctr_u8` becomes `.bss.a1..ctr_u8`: default section, 1-byte alignment from the split
  flag, extra dot, symbol name.
- `lastReset_u32` becomes `.bss.PORST.a4..lastReset_u32`: the pragma's name plus the
  symbol — the package's generated MemMap headers map power-on-cleared keywords to exactly
  this name. `PORST` marks the power-on reset class ([note 08](08_section_naming_core_partition_init_class.md)).
- Without `-individual_data_sections` both would share one `.bss` section and the linker
  could only move them together.

#### 4. Elsewhere
| Purpose | Green Hills (reference package) | GCC / Clang |
|---|---|---|
| One section per object | `-individual_function_sections`, `-individual_data_sections` | `-ffunction-sections -fdata-sections` |
| No common blocks | `--no_commons` | `-fno-common` |
| Section by pragma | `#pragma ghs section bss=".x"` | `__attribute__((section(".x")))` |
| Diagnostic to error | `--diag_error=N` | `-Werror=<name>` |
| Reproducible paths | `-dbg_source_root`, `-remap_dwarf_path` | `-ffile-prefix-map=old=new` |
| No start files | `-nostartfiles` | `-nostartfiles` |
| Cross-file checks | `-globalcheck` | `-flto` with `-Wlto-type-mismatch` |

**Related**
- [Compiler suite and target options](01_compiler_suite_and_target_options.md) · [Compile groups and flag authorisation](03_compile_groups_and_flag_authorisation.md) · [Section naming](08_section_naming_core_partition_init_class.md)
- [Build logs and failure triage](../../02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md)
- General: [Compiler flags that matter](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/02_compiler_flags_that_matter.md) · [Memory mapping](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
