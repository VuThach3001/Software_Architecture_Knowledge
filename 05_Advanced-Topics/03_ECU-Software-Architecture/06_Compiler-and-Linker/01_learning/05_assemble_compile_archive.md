---
id: ecu-compiler-and-linker-n-05-assemble-compile-archive
title: "Assemble, compile, archive"
kind: flow
packages: [NeoOs, NeoSwSCust, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.8" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/objects" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/linker/cmd" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/linker/libs" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/corepost/libs" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/obj_linker_cmd.lcf" }
    - { package: logs, path: "_neolog/neobuild/performanceLog.txt" }
    - { package: logs, path: "build.log" }
status: reviewed
---

# Cornell Notes

## Topic: Assemble, compile, archive

### Cue Column
- In which order do the six compile actions run, and which one takes almost all the time?
- How many objects does one build produce, and where do they go?
- Which three archives does the build create, and from what?
- Why is the OS archive *reduced*, and what is removed?
- Which prebuilt libraries join the link without being compiled?
- Why does an object that is in an archive not necessarily end up in the image?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    S["Sources"] --> O["Objects<br/>one per source"]
    O --> A["Archives<br/>indexed bundles"]
    P["Prebuilt libraries"] --> L["Linker"]
    A --> L
    L -->|"pulls only members that<br/>resolve a needed symbol"| E["Image"]
```
*Objects become archives; the linker takes from an archive only the members something needs.*

The compile stage turns every source into an object file, independently and therefore in
parallel. Large builds then bundle objects into **archives** (static libraries): one file
with an index of the symbols each member defines. Archives change link semantics: an
object passed directly is always linked, an archive member only if it resolves a symbol that
is still undefined — so the root symbols decide what enters the image. Both points are in the
general notes
[The compile pipeline](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/01_compile_pipeline_preprocess_to_object.md)
and [Object, archive, ELF, map, hex](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/04_object_archive_elf_map_hex.md).
In AUTOSAR's methodology this is the "compile ECU source code" step that feeds the
executable (TR_Methodology 2.7.8).

#### 2. In the Reference Package

```mermaid
gantt
    title build.compile, start times from the performance log
    dateFormat HH:mm:ss
    axisFormat %H:%M
    assemble 1 s                 :a1, 14:37:56, 14:37:57
    precompile checks 1 s        :a2, 14:37:57, 14:37:58
    compile 18 min 41 s          :crit, a3, 14:37:58, 14:56:40
    postcompile 2 s              :a4, 14:56:41, 14:56:43
    libgen 5 s                   :a5, 14:56:43, 14:56:48
    compile-compare 0 s          :milestone, a6, 14:56:48, 0m
```
*Six actions; only the compile takes measurable time. The link stage starts at 14:56:48.*

##### Six actions
1. **`build.compile.assemble`** — the assembly group: one file, the reset vectors
   `_neoout/neo_Reset_vectors.s`, assembled in 0.7 s.
2. **`build.compile.precompile`** — tool-interface version check and the saturation-instruction
   check of the prebuilt libraries ([note 04](04_compiler_abstraction_tool.md)).
3. **`build.compile.compile`** — the main C group, 6,551 files in 1,100.7 s of tool time,
   then the OS-extension group, 23 files in 5.8 s. With 8 threads that is about six files per
   second, or 1.3 s of one thread per file.
4. **`build.compile.postcompile`** — 2.4 s of bookkeeping (directories, lists).
5. **`build.compile.libgen`** — three archives in 5.1 s.
6. **`build.compile.neosafe_compile_compare`** — an optional recompile-and-compare of
   selected files; its source list is empty here, so it exits at once ("No Compile and compare
   verification Run"). The tool's user guide describes the matching task as a comparison
   of objects compiled on a distributed build cluster with the same objects compiled
   locally.

##### Objects
All 6,575 objects (6,551 + 23 + 1) land in **one flat folder**, `_neogen/neobuild/filegroup/objects`
(160 MB), next to 6,577 dependency makefiles in `_neogen/neobuild/filegroup/depends` (one per
object, plus two for the linker files). A flat folder needs unique base names across all
packages; the empty `lib_filenames_check.log` and `header_filenames_check.log` in
`_neolog/neobuild/module/build` suggest that the build checks for clashes (to verify).

##### Three archives
`libgen` writes `ar`-style **MRI scripts** to `_neogen/neobuild/filegroup/linker/cmd` and lets the
abstraction tool execute them; for the two project archives it translates the script into a
list file and one `ccarm -update_archive` call.

| Archive in `_neogen/neobuild/filegroup/linker/libs` | Built from | Size |
|---|---|---|
| `_prj_link_archive.a` | 6,552 objects: main C group + reset vectors | 157.5 MB |
| `_prj_neoos.a` | 23 objects of the OS-extension group | 1.5 MB |
| `_reduced_rtaos.a` | `RTAOS.a` from `corepost`, minus eight members | 1.5 MB |

The reduced OS archive is made in two MRI steps: copy the whole RTA-OS library into a
temporary archive, delete eight members — `disableallinterrupts.o`, `enableallinterrupts.o`,
`suspendallinterrupts.o`, `resumeallinterrupts.o`, `suspendosinterrupts.o`,
`resumeosinterrupts.o`, `getspinlock.o` and `idle.o` — and save it under the final name; the
deletion is a plain `ax -d` call. None of the deleted functions' names appear in the final
symbol table, so the project provides these services differently, probably as inline code in
the OS shell or the port layer (to verify).

##### Prebuilt libraries
`_neogen/neobuild/module/build/obj_linker_cmd.lcf` wraps the link inputs in one `GROUP( … )` of
eleven archives: the three above, six GLIWA T1 timing libraries delivered in
`NeoOs/neo_SwTrace<Device>R52GHS/` (`libt1base.a`, `libt1cont.a`, `libt1delay.a`,
`libt1flex.a`, `libt1mod.a`, `libt1scope.a`), and two prebuilt customer-shared libraries in
`NeoSwSCust`. A `GROUP` lets the linker search the archives repeatedly until no new symbol is
resolved, so their order does not matter.

##### What the link really takes
The relocatable map's module summary names, for every input section, the archive member it
came from. Counting distinct members:

| Archive | Members linked |
|---|---|
| `_prj_link_archive.a` | 4,135 of 6,552 |
| `_prj_neoos.a` | 20 of 23 |
| `_reduced_rtaos.a` | 57 |
| Two prebuilt customer-shared libraries | 2,309 and 10 |
| Six timing libraries | 38 together |

About 2,400 project objects contribute nothing. The ones checked are variant files for
another device family or for the virtual ECU (for example `adc_vecu.o`): compiled for every
build, but empty or unreferenced on this target (to verify for the rest).

#### 3. Worked Example
**Where did `Os_ScheduleQ` come from?**

1. The OS generator wrote its C source in `corepost` and built it into `RTAOS.a`.
2. `libgen` copied that library into `_reduced_rtaos.a`; this member was not one of the eight
   deletions.
3. The relocatable link pulled it because other kernel code calls it.
4. The access-frequency relocation list names it as
   `_reduced_rtaos.a(Os_ScheduleQ.o(...Os_ScheduleQ))` with about 326 accesses per second,
   so it goes to the most-used code group of core 0 ([note 08](08_section_naming_core_partition_init_class.md)).

So one function's origin crosses three stages: generation, archiving and the link.

#### 4. Elsewhere
| Step | Reference package | GNU toolchain |
|---|---|---|
| Archive script | MRI script → `ccarm -update_archive` | `ar -M < script.mri` or `ar rcs lib.a *.o` |
| Delete members | `ax -d lib.a a.o b.o` | `ar d lib.a a.o b.o` |
| Repeated search | `GROUP( … )` in a linker command file | `--start-group … --end-group` |
| Force a root | `-u neo_Main_Core0` | `-u symbol` or `KEEP()` in the script |

> [!TIP]
> To find which objects of an archive were linked, read the module summary of a *map that
> still knows the archive* — here the relocatable map, because the absolute link only sees one
> merged ELF ([note 10](10_reading_the_map_file.md)).

**Related**
- [Compile groups and flag authorisation](03_compile_groups_and_flag_authorisation.md) · [Three-step link](09_three_step_link.md)
- [Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md) · [Generated kernel and headers](../../09_OS-and-Scheduling/01_learning/03_generated_kernel_and_headers.md)
- General: [Object, archive, ELF, map, hex](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/04_object_archive_elf_map_hex.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
