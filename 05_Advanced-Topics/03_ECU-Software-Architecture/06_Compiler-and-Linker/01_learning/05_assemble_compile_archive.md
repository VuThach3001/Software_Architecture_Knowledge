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
- Where do the objects of a build go, and what does a flat folder require?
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
    title build.compile in the demo build (invented times)
    dateFormat HH:mm:ss
    axisFormat %H:%M
    assemble 5 s                 :a1, 10:19:00, 10:19:05
    precompile checks 5 s        :a2, 10:19:05, 10:19:10
    compile 13 min 20 s          :crit, a3, 10:19:10, 10:32:30
    postcompile 10 s             :a4, 10:32:30, 10:32:40
    libgen 20 s                  :a5, 10:32:40, 10:33:00
```
*The compile stage with the invented times of the [demo build](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md): almost all of the time goes into the compile action. The link stage starts at 10:33.*

##### Six actions
1. **`build.compile.assemble`** — the assembly group: one file, the reset vectors
   `_neoout/neo_Reset_vectors.s`.
2. **`build.compile.precompile`** — tool-interface version check and the saturation-instruction
   check of the prebuilt libraries ([note 04](04_compiler_abstraction_tool.md)).
3. **`build.compile.compile`** — the main C group, 6,551 files,
   then the OS-extension group, 23 files. The tool compiles several files at the same time. In an invented example
   with 8 threads and 6,000 files in 800 s, that is 7.5 files per second, or about 1.1 s of one thread per file.
4. **`build.compile.postcompile`** — bookkeeping (directories, lists).
5. **`build.compile.libgen`** — three archives.
6. **`build.compile.neosafe_compile_compare`** — an optional check of the tool
   chain. The tool's user guide describes the matching task: it compiles selected files
   again on the local machine and compares the objects with those from a distributed build
   cluster. A project configures which files take part.

##### Objects
All 6,575 objects (6,551 + 23 + 1) land in **one flat folder**, `_neogen/neobuild/filegroup/objects`,
next to 6,577 dependency makefiles in `_neogen/neobuild/filegroup/depends` (one per
object, plus two for the linker files). A flat folder needs unique base names across all
packages; the files `lib_filenames_check.log` and `header_filenames_check.log` in
`_neolog/neobuild/module/build` suggest that the build checks for clashes (to verify).

##### Three archives
`libgen` writes `ar`-style **MRI scripts** to `_neogen/neobuild/filegroup/linker/cmd` and lets the
abstraction tool execute them; for the two project archives it translates the script into a
list file and one `ccarm -update_archive` call.

| Archive in `_neogen/neobuild/filegroup/linker/libs` | Built from |
|---|---|
| `_prj_link_archive.a` | 6,552 objects: main C group + reset vectors |
| `_prj_neoos.a` | 23 objects of the OS-extension group |
| `_reduced_rtaos.a` | `RTAOS.a` from `corepost`, minus a few members |

The reduced OS archive is made in two MRI steps: copy the whole RTA-OS library into a
temporary archive, delete a few members, and save it under the final name; the
deletion is a plain `ax -d` call. This is a general way to replace single functions of a library: the project
provides its own version, and the linker cannot find two definitions of the same symbol.

##### Prebuilt libraries
`_neogen/neobuild/module/build/obj_linker_cmd.lcf` wraps the link inputs in one `GROUP( … )` of
eleven archives: the three above, six GLIWA T1 timing libraries delivered in
`NeoOs/neo_SwTrace<Device>R52GHS/` (`libt1base.a`, `libt1cont.a`, `libt1delay.a`,
`libt1flex.a`, `libt1mod.a`, `libt1scope.a`), and two prebuilt customer-shared libraries in
`NeoSwSCust`. A `GROUP` lets the linker search the archives repeatedly until no new symbol is
resolved, so their order does not matter.

##### What the link really takes
The relocatable map's module summary names, for every input section, the archive member it
came from. Counting distinct members shows how much of an archive is used. An invented example: an archive has 100
members and the map names 70 of them. The other 30 contribute nothing to the image.

Such members are normal when shared packages contain variant files, for example for
another device family or for the virtual ECU (`adc_vecu.o`). They are compiled for every
build, but they are empty or unreferenced on this target.

#### 3. Worked Example
**Where did `Os_ScheduleQ` come from?**

1. The OS generator wrote its C source in `corepost` and built it into `RTAOS.a`.
2. `libgen` copied that library into `_reduced_rtaos.a`; this member was not one of the
   deletions.
3. The relocatable link pulled it because other kernel code calls it.
4. The access-frequency relocation list names it as
   `_reduced_rtaos.a(Os_ScheduleQ.o(...Os_ScheduleQ))` with its access rate,
   and the rate decides in which code group it goes ([note 08](08_section_naming_core_partition_init_class.md)).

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
