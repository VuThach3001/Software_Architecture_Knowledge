---
id: ecu-compiler-and-linker-n-09-three-step-link
title: Three-step link
kind: flow
packages: [NeoConf, generated_intermediates, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.8" }
    - { release: R19-11, document: SWS_OS, section: "7.9" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/opt/linker_gen_relocatable_elf.opt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/opt/msgcopy.opt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/opt/linker_gen_absolute_elf.opt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/data/neomsgcp/neomsgcp_adaptrefs.txt" }
    - { package: logs, path: "_neolog/neobuild/module/build/msgcopy.log" }
    - { package: logs, path: "_neolog/neobuild/module/build/linker_gen_relocatable_elf.log" }
    - { package: logs, path: "_neolog/neobuild/performanceLog.txt" }
    - { package: binaries, path: "_bin/neobuild" }
status: reviewed
---

# Cornell Notes

## Topic: Three-step link

### Cue Column
- What are the three link steps, their inputs, outputs and times?
- What does a relocatable link produce that an absolute link cannot be edited into?
- What exactly does the middle step change, and where do its instructions come from?
- Why are thousands of variable references redirected to `…__C<n>_<m>` copies?
- How does the absolute link get by with a single input file?
- What can the logs of the link steps tell you, and where do you check the copies themselves?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    O["Objects + archives"] --> R["1 Relocatable link<br/>merge, group, keep relocations"]
    R --> E["2 Edit the merged object<br/>while references are still symbolic"]
    E --> A["3 Absolute link<br/>assign addresses"]
    A --> X["Executable + map"]
```
*Linking in stages: merge first, change what can only be changed before addresses are fixed, then place.*

A linker can stop half-way: with a "relocatable" output it merges all inputs into one object,
resolves what it can, but keeps addresses open and every reference as a **relocation** — a note
"put the address of symbol S here". That merged object can be linked again later, and in
between, tools can work on it: rename sections, drop objects, or change which symbol a
relocation points to. Once an absolute link has written real addresses into the code, such an
edit would mean patching instruction encodings. The general description of partial links is
in [Linker and linker scripts](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md).
AUTOSAR only names the result — the executable and its map (TR_Methodology 2.7.8). Why an ECU
might want to edit references at all comes from multicore data consistency: a multicore OS
runs tasks on several cores truly in parallel (SWS_OS 7.9), so shared data can change in the
middle of a reader's run unless the reader works on a copy.

#### 2. In the Reference Package

![The build from compile groups to the linked ELF: eight steps lighting up in order, with the three link steps in the middle](assets/09_three_step_link-sources-to-elf.svg)

*Animated: the steps light up in build order, 1.5 s each. As a still picture: compile and
archive feed two generated linker files; steps 4–6 are the three-step link.*

```mermaid
sequenceDiagram
    participant L as linkerpreproc
    participant R as linker.relocatable
    participant V as linker.vared
    participant A as linker.absolute
    participant H as hexgen
    L->>R: rel_linker_cmd.lcf
    Note over R: 11 archives, -relobj, 31 s
    R->>V: relocatable.elf (184 MB)
    Note over V: gvared + neomsgcp_adaptrefs.txt, 4.5 s
    V->>A: reloc_vared.elf (187 MB)
    L->>A: prj_linker_cmd.lcf
    Note over A: one input, 22 s
    A->>H: final ELF in _bin/neobuild (122 MB) + map
```
*The four link actions of one build and the files they hand on; start times 14:56:48 to 14:58:01 in the performance log.*

##### Step 1: relocatable link
`build.link.linker.relocatable` calls the compiler driver with the same option profile as the
compile (minus `-c`), plus:

- `-relobj` — produce a relocatable object, not an executable;
- `-T _neogen/neobuild/module/build/rel_linker_cmd.lcf` — the grouping rules from `group.inv`;
- `@…/obj_linker_cmd_ghs_mode.lcf` — the eleven archives ([note 05](05_assemble_compile_archive.md));
- `-u neo_Main_Core0` — make the core-0 entry the root of the archive search;
- `-map=…/relocatable.map` — a 204 MB map of 1.6 million lines, the only one that still names
  the archive member of every input section.

The result, `relocatable.elf` (184 MB), already has its input sections grouped, sorted by
alignment and named as in [note 08](08_section_naming_core_partition_init_class.md), and the
linker file records every group's size and alignment as symbols for the next link. The log
has 30 warnings "section … is not being included; … appears to be empty" — template
patterns that matched sections with no content — and one about a pattern for a module that
is not part of the link. Harmless here, but worth diffing between builds.

##### Step 2: reference adaptation for message copies
`build.link.linker.vared` runs the abstraction-tool task `msgcopy`, which calls the Green Hills
reference editor:

| Input | Role |
|---|---|
| `relocatable.elf` | The merged object |
| `_neogen/neobuild/module/data/neomsgcp/neomsgcp_adaptrefs.txt` | Instructions, generated in the data stage: 16,015 lines (after a comment header) of the form "in function F, replace variable V by V's copy `V__C<n>_<m>`" for 2,779 functions |
| `reloc_vared.elf` | Output; it carries the instruction file as an extra section `.VarEd_Info` (exactly 1,432,607 bytes, the file's size) |

The idea: data written by one task and read by another (possibly on another core) must not
change in the middle of the reader's run. The message-copy mechanism gives each reading
context its own **copy**, refreshed at defined points by generated copy processes; atomic
send and receive groups keep related signals consistent (switches
`ENABLE_NEOMSGCP_ATOMIC_SEND_GROUP`, `…_RECEIVE_GROUP` in `parameter.log`;
`coherency_report.xml` lists the groups). Instead of recompiling every reader to use its copy,
the build **rewrites the readers' relocations** in the merged object. The copy suffix
`__C<n>_<m>` most likely names a copy set per task context (to verify); the most frequent,
`__C8_2`, has about 3,900 references. The compile flag `-Xgvared` makes the generated code
safe for this rewrite: the Green Hills supplementary manual says it switches off optimisations
that do not work with `gvared` ([note 02](02_compiler_flags_explained.md)). The same manual
describes `gvared` as replacing, per function, references to an original symbol with
references to an alias, read from a control file; `-efull` copies that file into
`.VarEd_Info`.

One instruction file serves more than one software variant. So the log also names
instructions that found nothing to change, for example because a function is not part of this
variant or because the compiler has optimised a read away.

> [!NOTE]
> The editor does what its instruction file says. Whether a reader works on a copy is
> therefore decided earlier, when the data stage generates this file. Check it there: the
> coherency report lists the groups, and the cross reference in the map file shows which
> function uses which symbol.

##### Step 3: absolute link
`build.link.linker.absolute` links a **single** input, `reloc_vared.elf`, with
`-T prj_linker_cmd.lcf` (regions and placement from `locate.inv`), the same `-u` root and
map options, and writes `_bin/neobuild/<project>.elf` (122 MB with DWARF) and the map
([note 10](10_reading_the_map_file.md)). The build asks to remove `-delete` and `-data_delete`
(unused-code and unused-data removal); they are not on the command line, so the tool only
warns that it could not remove them. This is also the step where the linker can compare the
modules with each other. With the cross-module checks of
[note 02](02_compiler_flags_explained.md) it reports a function whose definition and call do
not have the same types. A compiler that sees one file at a time cannot find this.

Then `build.link.hexgen` writes the hex file twice and compares it
([note 01](01_compiler_suite_and_target_options.md)); everything after that belongs to
[Post-Build](../../07_Post-Build/README.md).

#### 3. Worked Example
**One reference, three states.** A runnable `Flt_Proc_10ms` (illustrative) reads `Spd_v`,
written by a 1 ms task on another core.

| After | Instruction in `Flt_Proc_10ms` | Relocation |
|---|---|---|
| Compile | load from `Spd_v` | `R_ARM_…` → `Spd_v` |
| Step 1 | same, now inside one merged object | → `Spd_v` |
| Step 2 | same instruction | → `Spd_v__C5_0` (its copy) |
| Step 3 | load from the address of the copy in RAM | resolved |

The source never mentions the copy. Debugging the variable in `Flt_Proc_10ms` therefore means
watching `Spd_v__C5_0`, not `Spd_v`; the map's cross reference shows which addresses use which.

#### 4. Elsewhere
| Step | Reference package | GNU toolchain |
|---|---|---|
| Relocatable link | `ccarm -relobj -T rel.lcf` | `ld -r -T rel.ld` (`gcc -r`) |
| Edit references | `gvared` with an instruction file | `objcopy --redefine-sym` (global only, not per function) |
| Absolute link | `ccarm -T prj.lcf one.elf` | `ld -T final.ld merged.o` |
| Consistent copies without binary edits | — | Generated code reading the copies directly (e.g. RTE implicit communication) |

AUTOSAR RTE implicit communication solves the same consistency problem at source level:
the generated RTE gives each task a buffered copy. The reference package does it in the binary,
which also covers legacy code that never goes through the RTE.

**Related**
- [Memory layout inventory to linker file](06_memory_layout_inventory_to_linker_file.md) · [Linker file anatomy](07_linker_file_anatomy.md) · [Reading the map file](10_reading_the_map_file.md)
- [Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md) · [Post-Build](../../07_Post-Build/README.md) · [Multicore and Variants](../../14_Multicore-and-Variants/README.md)
- General: [Linker and linker scripts](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
