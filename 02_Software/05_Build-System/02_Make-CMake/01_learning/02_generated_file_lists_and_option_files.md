---
id: make-cmake-n-02-generated-file-lists-and-option-files
title: Generated file lists and option files
kind: concept
packages: [generated_intermediates, logs, NeoTOOLCONF]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.8" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2.2" }
  code:
    - { package: logs, path: "_neolog/neobuild/fileinfo.csv" }
    - { package: logs, path: "_neolog/neobuild/All_Commands.log" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_lists" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/CompileGroups" }
status: reviewed
---

# Cornell Notes

## Topic: Generated file lists and option files

### Cue Column
- Why do large builds stop listing source files by hand?
- What goes wrong when a build "globs" a folder for `*.c`?
- What is a response file (`@file`), and which limit does it get around?
- What is the difference between a file list, an option file and a compile group?
- How does a generated configuration file find its way into the compiler's source list?
- Which file would you read to see the exact command a tool was given?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    INV[("Workspace files")] --> CLS["Classify each file<br/>type · role · package"]
    RULES[/"Inclusion and exclusion rules"/] --> CLS
    CLS --> L1["Source list"]
    CLS --> L2["Header folders"]
    CLS --> L3["Data and description lists"]
    L1 --> GRP["Compile group<br/>list + option file"]
    L2 --> GRP
    GRP --> TOOL["Compiler run<br/>tool --options group.opt"]
    TOOL --> OBJ[("Objects + object list")]
```
*Instead of a makefile naming every file, a build inventories the workspace, classifies each file and writes lists; a compile group pairs one list with one option file.*

**Lists instead of rules.** A makefile that names every source works for fifty files. With
thousands of files from dozens of suppliers it breaks down: every new file needs an edit,
and a file that is forgotten is simply not built. Large builds therefore **generate** their
file lists from an inventory of the workspace. Two approaches are common:

- **Globbing** — "all `*.c` under `src/`". Simple, but the build tool only re-scans when it
  is told to: CMake's `file(GLOB …)` is evaluated at configure time, so a new file is
  ignored until CMake runs again (`CONFIGURE_DEPENDS` asks it to re-check on every build).
  Globbing also picks up files nobody meant to build.
- **Classification** — every file gets a type and a role (source, header, generated
  source, description, library), from its name, folder or a manifest, and rules decide
  which list it belongs to. The lists are themselves build outputs, written before the
  compile step and kept on disk where they can be inspected.

**Generated sources must be declared.** A file that a generator writes during the build
does not exist when the lists are first made. It has to be announced as a *product* of the
generator step — in CMake as the `OUTPUT` of `add_custom_command`, in AUTOSAR's build
action manifest as the created data of an action (TPS_GenericStructureTemplate 10.2.1, 10.2.2) —
so that the list can contain it and the compiler waits for it.

**Option files.** Command lines become long: hundreds of include folders, dozens of
defines, thousands of source names. Windows limits a command line to about 32,000
characters, and long lines are unreadable in logs. Most tools therefore accept a
**response file** or **option file**: `gcc @flags.rsp` reads arguments from `flags.rsp`
exactly as if typed. Writing options to a file has two side benefits: the file is a
record of *exactly* what the tool was told, and a changed option file can itself be a
dependency, so a flag change triggers a rebuild.

```text
# compile_group.opt (self-written illustration)
--src_list    build/lists/app_c.lst
--incl_dirs   build/inc/project build/inc/generated
--c_standard  c99
--defines     NDEBUG BOARD_REV=3
--obj_dir     build/obj
--dep_dir     build/dep
```

**Groups.** Files that are compiled with the same options form a **compile group** (CMake
calls it a target with its own properties). A project typically has a few: application C,
assembler, a library that needs special flags. Each group is a list plus an option set,
and its result is an object list for the archiver or the linker. A JSON
`compile_commands.json`, written by CMake with `CMAKE_EXPORT_COMPILE_COMMANDS`, is the same
information in a form that editors and static-analysis tools read.

#### 2. In the Reference Package

```mermaid
flowchart LR
    FI["_neolog/neobuild/fileinfo.csv<br/>15,494 files classified"] --> SL["filegroup/src_lists<br/>37 lists by kind"]
    FI --> CG["compiler/src_lists<br/>3 compile groups"]
    IG["_neolog/neobuild/ignoreinfo.csv<br/>144 files excluded"] -.-> FI
    CG --> OPT["compiler/opt/*.opt"]
    OPT --> CS["compiler abstraction tool"]
    CS --> OL["compiler/obj_lists"]
    CS --> DEP["depends/*_depend.mak"]
```
*The software build's file inventory decides every list; the compile groups carry an option file each, and the compiler run leaves object lists and dependency files.*

The software build writes no makefiles by hand; it generates lists and option files in
`_neogen/neobuild/filegroup` (details per folder in
[Workspace folders](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/02_workspace_folders.md)):

- **Inventory.** `_neolog/neobuild/fileinfo.csv` lists 15,494 files with their folder, a **file
  class** (for example `SWSRC` hand-written source, `SWHDR` header, `PJTSRC` and `PJTHDR`
  generated configuration source and header, `PJTBSWMD` generated module description) and
  the **file list** they go into (for example `PRJ_SOURCE_FILES`, 5,232 files).
  `_neolog/neobuild/ignoreinfo.csv` records the 144 files a rule excluded, with the rule.
- **Lists.** `filegroup/src_lists` holds 37 `.lst` files by kind (AUTOSAR descriptions,
  data descriptions, OS headers, …), 163 `.lst` files in `_neogen/neobuild` overall.
- **Compile groups.** `filegroup/compiler` has three: project C (6,551 sources, of which
  1,234 come from `_neoout` and 103 from `_neogen`), a small OS-related C group (23 sources, with
  an extra trace option) and an assembler group with a single source, the reset vectors
  `_neoout/neo_Reset_vectors.s`. Each has a source list, an option file (`opt/*.opt`, 20 to 32
  lines: task, source list, the include folders in order, C standard, flags to add and
  remove, a check against the list of authorised flags in `NeoTOOLCONF/ToolConfig/CompileGroups`,
  object and dependency folders) and an object list; the two C groups also write a resolved
  tool command (`mak/*_tool_cmd.mak`). Together the three object lists name all 6,575 objects.
- **Linker.** `filegroup/linker` holds option files and archiver scripts per library.
- **The record.** `_neolog/neobuild/All_Commands.log` logs every tool call of the software build
  (about 6,600 commented commands); 25 of them pass an `--optionsfile`.

The flags themselves and their authorisation are the subject of
`05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker` (note 03).

#### 3. Worked Example
**Follow one generated file into the compiler.**

1. The NvM manifest says its code generator creates artifacts of class `PJTSRC` named
   `NvM_*` with type `c` (`Mem/NvM/NvM_NEOBAM.arxml`).
2. The generator writes `_neoout/NvM_Cfg.c` during the configuration process.
3. The software build's inventory classifies it: row `NvM_Cfg.c` in `_neoout`, class
   `PJTSRC`, list `CORECFG_NEOOS_SRC_FILES`.
4. The project C compile group lists it (`compiler/src_lists/_prj_c_compilegroup.lst`),
   next to the hand-written `Mem/NvM/NvM_Init.c`.
5. The compiler run, driven by `compiler/opt/_prj_c_compilegroup.opt`, writes
   `objects/NvM_Cfg.o` and `depends/NvM_Cfg_depend.mak`.

The class name is the link: the manifest that produced the file and the inventory that
lists it use the same vocabulary. More on the manifests in
[Build action manifests](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/03_build_action_manifests.md).

#### 4. Elsewhere
| Need | Reference package | CMake / Ninja | Plain Make |
|---|---|---|---|
| Which files to build | Inventory + classes + rules (`fileinfo.csv`) | `add_library(... sources)`, `file(GLOB)` | variables, `$(wildcard)` |
| Generated sources | Manifest "created data" class | `add_custom_command(OUTPUT …)` | rule with the file as target |
| Options per group | `.opt` file per compile group | target properties, toolchain file | per-rule `CFLAGS` |
| Exact commands | `All_Commands.log` | `compile_commands.json`, `ninja -t commands` | `make -n` |

**Related**
- [Dependency driven builds](01_dependency_driven_builds.md) — what the lists feed into
- [CMake](../02_Cmake/README.md) — targets, toolchain files, generators
- Specific: [Workspace folders](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/02_workspace_folders.md) · [Generated configuration code and reports](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/08_generated_configuration_code_and_reports.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
