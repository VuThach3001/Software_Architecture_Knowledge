---
id: ecu-compiler-and-linker-n-03-compile-groups-and-flag-authorisation
title: Compile groups and flag authorisation
kind: concept
packages: [NeoTOOLCONF, NeoOs, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.8" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2.3" }
  code:
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/CompileGroups/flags_authorization_list.xml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/opt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/src_lists" }
    - { package: logs, path: "_neolog/neobuild/parameter.log" }
    - { package: logs, path: "_neolog/neobuild/filegroup/compiler/groups" }
status: reviewed
---

# Cornell Notes

## Topic: Compile groups and flag authorisation

### Cue Column
- What is a compile group, and which three does the reference package build?
- Why do the OS extensions get a group of their own?
- Where does a project add or remove a compiler or linker flag?
- What is the flag authorisation list, and what happens when a flag is not on it?
- Why does every link of this build print "not found in authorized add flag list"?
- Which files describe one group, and which files does it leave behind?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    P["Project parameters<br/>add / remove flags"] --> CG["Compile group<br/>source list + options"]
    D["Tool profile<br/>for device + compiler"] --> CG
    CG --> CHK{"Extra flag on the<br/>authorised list?"}
    CHK -->|"yes"| RUN["Compile"]
    CHK -->|"no"| W["Warn and compile anyway"]
    W --> RUN
```
*A compile group pairs a list of sources with one set of options; flags the project adds are checked against an authorised list before the command is built.*

In a large build, not every file needs different options, but some sets do: assembly
versus C, a library compiled for a different safety level, a module that needs an extra
macro. Build systems express this with **groups** (targets in CMake, rule sets in Make):
one source list, one option set. A product line adds a second concern — the platform team
tunes a tested flag profile for each device and compiler, and projects should change it only
in controlled ways. One way is an **allow list** of flags a project may add or remove, kept
next to the tool configuration. AUTOSAR's methodology only says that object code is compiled
and linked into the executable (TR_Methodology 2.7.8); how a build action describes its
environment is left to free-form properties (TPS_GenericStructureTemplate 10.2.3). The
general reasoning for controlled flags is in
[Compilers / GCC, note 02](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/02_compiler_flags_that_matter.md).

#### 2. In the Reference Package

##### Three compile groups
| Group | Task | Sources | What is special |
|---|---|---|---|
| `_prj_s_compilegroup` | `assemble_s_files` | 1: `_neoout/neo_Reset_vectors.s` | Only assembly file: the reset vectors, generated into `_neoout` |
| `_prj_c_compilegroup` | `compile_c_files` | 6,551 C files from almost every package, `_neoout` and `_neogen/neobuild/filegroup/src_files/<stage>` | The default group |
| `_neoos_c_compilegroup` | `compile_c_files` | 23 C files of the OS extensions: scheduling extension, OS shell, measurement, multi-stack trace, software trace with its timing-tool configuration | Timing-tool switch on (`--gliwa_t1 y`), which adds one macro to the command |

The OS extensions get their own group because they are built with the GLIWA T1 timing
instrumentation switched on (`ENABLE_GLIWA_T1 = productive` in the build parameters), which
the rest of the code does not need; the extra macro, `-DRBA_SWTRACE_SHAREDBUILD_GLIWAON`,
by its name selects a "shared build" variant of the trace integration with the timing tool on
(to verify in the trace sources). Otherwise both C groups use identical flags. The OS kernel is not in any
group — it arrives as a finished archive ([note 05](05_assemble_compile_archive.md)).

##### What describes a group
Each group leaves the same set of files, named after it:

```mermaid
flowchart LR
    SL["src_lists/&lt;group&gt;.lst<br/>sources"] --> OPT["opt/&lt;group&gt;.opt<br/>generic options"]
    OPT --> TOOL["Compiler-abstraction tool"]
    TOOL --> MAK["mak/&lt;group&gt;_tool_cmd.mak<br/>real command"]
    TOOL --> OL["obj_lists/&lt;group&gt;_o.lst<br/>objects"]
    TOOL --> ST["state/&lt;group&gt;_state.txt<br/>OK"]
    TOOL --> LOG["_neolog/…/groups/&lt;group&gt;.log<br/>diagnostics"]
```
*All under `_neogen/neobuild/filegroup/compiler/` except the log; the `.opt` file is the group's whole definition.*

The `.opt` file holds generic keys, not compiler flags: the task, the source list, nine include
folders (`_neogen/neobuild/filegroup/includes/<stage>`), `--debug y`, `--cpu_type`, `--pic n`,
`--stack_usage y`, `--c_standard c99`, `--add_flags`, `--del_flags`, the authorisation check
switch and list, object and dependency folders, and log destinations. The abstraction tool
turns them into the 88-word command ([note 04](04_compiler_abstraction_tool.md)).

##### Where a project adds or removes flags
`_neolog/neobuild/parameter.log` records the build parameters that feed the groups. Five pairs
matter here:

| Parameter pair | Used by | Value in this build |
|---|---|---|
| `COMPILER_ADD_FLAGS` / `_DEL_FLAGS` | both C groups | four header-name macros, `-fNaN_cmp_unordered` / nothing |
| `ASSEMBLER_ADD_FLAGS` / `_DEL_FLAGS` | assembly group | `-fNaN_cmp_unordered` / nothing |
| `LINKER_INV_REL_…`, `LINKER_INV_ABS_…` | preprocessing the two linker inventories | `-D__ghs__` / nothing |
| `LINKER_REL_…` | relocatable link | `-u neo_Main_Core0`, two warning switches, linker diagnostic 283 as error and 587 (a global used with another type than defined) suppressed / nothing |
| `LINKER_ABS_…` | absolute link | same adds / remove `-delete -data_delete` |

##### The authorisation list
`NeoTOOLCONF/ToolConfig/CompileGroups/flags_authorization_list.xml` (2,333 lines) is a tree:
a list of 21 **device types**, each with six **tasks** (`compile_c_files`,
`create_c_temp_files`, `gen_relocatable_elf`, `gen_absolute_elf`,
`preprocess_relocatable_inv`, `preprocess_absolute_inv`), each with an `ADD_FLAGS` and a
`DEL_FLAGS` list. Comments tie every task to the parameter pair above (for example
`gen_absolute_elf` ↔ `LINKER_ABS_ADD_FLAGS` / `_DEL_FLAGS`). The entries are GCC-style
flags (`-ffunction-sections`, `-fdata-sections`, `-O2`, `-Os`, `-fno-jump-tables`, an
assembler option for saturation instructions), so the list was written for GCC-based
toolchains of other devices; its history notes say that new entries need a review board's
approval.

The device of this project is **not** in the list. The consequence is visible in every log:
each added flag is reported as `NEOCOMPABS-WARNING: Invalid flag "…", not found in authorized add
flag list` — five times per C group, six times per link, once per inventory — and the build
goes on. The two link-time *delete* flags produce two more warnings, and then two more
saying they "could not be removed … (not found)", because the command never contained them.

> [!NOTE]
> The check is advisory: in this project it warns and never stops the build. It only works
> as a gate if someone reads the warnings — or if the device is added to the list so that
> the expected flags stop producing noise.

#### 3. Worked Example
**Adding a macro to every C file.** A developer wants `-DMYTRACE=1` everywhere.

1. Append it to `COMPILER_ADD_FLAGS` in the project's build configuration; the next build
   shows it in `parameter.log`.
2. Both C groups' `.opt` files now carry it in `--add_flags`; the `.mak` files show it at the
   end of `COMPILER_FLAGS`.
3. The group logs gain one line each: `Invalid flag "-DMYTRACE=1", not found in authorized
   add flag list`. The build continues.
4. The assembly group is unaffected — it reads `ASSEMBLER_ADD_FLAGS`.
5. To apply it only to the OS extensions, a separate parameter for that group would be
   needed; none is visible in `parameter.log`, so per-group flags are not a project knob
   here (to verify).

#### 4. Elsewhere
| Concept | Reference package | CMake | Bazel |
|---|---|---|---|
| Group | Compile group with `.opt` file | Target with `target_compile_options` | `cc_library` with `copts` |
| Project-wide extra flags | `COMPILER_ADD_FLAGS` | `CMAKE_C_FLAGS`, toolchain file | `--copt` |
| Removing a default flag | `COMPILER_DEL_FLAGS` | Edit the list property (no built-in removal) | `--features=-name` |
| Allow list | `flags_authorization_list.xml`, warns | Custom check in CI | Toolchain features restrict flags |

**Related**
- [Compiler flags explained](02_compiler_flags_explained.md) · [Compiler abstraction tool](04_compiler_abstraction_tool.md) · [Assemble, compile, archive](05_assemble_compile_archive.md)
- [Build logs and failure triage](../../02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md) · [Package atlas: NeoOs](../../18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md)
- General: [Make / CMake](../../../../02_Software/05_Build-System/02_Make-CMake/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
