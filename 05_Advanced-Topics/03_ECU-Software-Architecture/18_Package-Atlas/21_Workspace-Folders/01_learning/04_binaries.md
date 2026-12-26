---
id: atlas-workspace-folders-n-04-binaries
title: "_bin — the results that leave the build"
kind: package
packages: [binaries, generated_intermediates, NeoTOOLCONF, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.8, 3.6.2.2, 3.6.2.21, 3.6.2.22, 3.6.2.23" }
  code:
    - { package: binaries, path: "_bin/neobuild" }
    - { package: binaries, path: "_bin/neobuild/filegroup" }
    - { package: binaries, path: "_bin/mtp" }
status: reviewed
---

# Cornell Notes

## Topic: _bin — the results that leave the build

### Cue Column
- Which file do I give to the flash tool, to the calibration tool and to the debugger?
- Why is there more than one A2L file?
- Which map file answers which question?
- What do I save before a rebuild?

### Notes Section

#### 1. Essence
The build of the ECU executable ends with files for different readers (TR_Methodology 2.7.8). The flash tool wants bytes and addresses. The debugger
wants symbols. The calibration tool wants names, units and addresses of labels. General topic:
[Compilers / GCC](../../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md) explains ELF, map and hex.

#### 2. In the Reference Package

##### Purpose
`_bin` holds what people and tools outside the build need. Everything else stays in `_neogen`.

| Question | Answer |
|---|---|
| Who writes it? | The stage that makes a file writes it here directly. A script after the build adds the model for the checks. |
| In which stage? | Phase 2: `coreproc`, the link, `asap2` and `exectarget`; `_bin/mtp` after the build |
| Who reads it? | Flash tool, calibration tool, debugger, analysis tools. Later stages of phase 2 read the ELF, hex and A2L files too. |
| May I edit it? | No. An edited hex file no longer fits to its checksums, its A2L and its ELF. |
| May I delete it? | Yes, if nobody needs this build any more. Then phase 2 must run again, and after it the model export for `_bin/mtp`. |

##### Position
Cluster *Workspace Folders*. It is the exit of the build.

```mermaid
flowchart LR
  N["_neogen"] --> W["Link, asap2,<br/>exectarget"]
  W --> B["_bin/neobuild"]
  B -->|"ELF, A2L"| W
  B --> R["writeback:<br/>entry in the database"]
  B -->|"hex"| F["Flash tool"]
  B -->|"A2L, hex"| C["Calibration<br/>tool"]
  B -->|"ELF"| D["Debugger"]
  B -->|"ELF"| X["Model export"]
  X --> M["_bin/mtp"]
  classDef out fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class N inp
  class B,M out
  class W,R,F,C,D,X oth
```
*Several stages fill the folder, and later ones read from it. Each tool outside the build takes its own kind of file.*

##### Folder tree
| Folder | Content |
|---|---|
| `_bin/neobuild` | The files that are handed out |
| `_bin/neobuild/filegroup/interfaces` | Results of the link steps: ELF and map files, list of objects, command file of the linker |
| `_bin/neobuild/filegroup/results` | A second variant of the image |
| `_bin/neobuild/module` | The merged export of the core configuration, for tools that work on the finished image |
| `_bin/mtp` | The model that a script makes from the ELF file for access and allocation checks |

##### Files by role
| File | What it is for |
|---|---|
| `<project>.hex` | The final image for the flash tool. The calibration tool uses it as reference data. |
| `<project>.a2l` | The final description for measurement and calibration |
| Further A2L files | Earlier steps of the A2L chain, and a variant for other tools |
| `<project>.elf` | Program with symbols and debug information, for debugger and analysis |
| `<project>.dla`, `<project>.dnm` | Debug information in the format of the Green Hills debugger |
| `<project>.map` | Final addresses of all symbols |
| Relocatable ELF and its map | Result of the first link step, before the final addresses exist |

| Problem | Open first |
|---|---|
| At which address is this variable? | The final map file |
| Which object file brings this function? | The map file of the relocatable link |
| A label is missing in the calibration tool | The final A2L, then the earlier A2L files in the order of the chain |
| The debugger shows no source lines | Check that the ELF comes from the same build as the image |

##### Configuration and generated output
The link writes the ELF and map files. The stage `asap2` writes the first A2L files. The stage `exectarget` writes the final hex file and the final A2L file.

The last stage, `writeback`, does not copy these files. It enters the results of the build into the workspace database, see [Root files](10_root_files.md). A switch in
`NeoTOOLCONF/NeoMake` turns this step on.

> [!WARNING]
> The files of one build belong together. Never mix the hex file of one build with the A2L or ELF file of another one, because the addresses can differ.
> Copy the complete set to a safe place before you start a rebuild. A rebuild cleans the old results first.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `_neogen/neobuild` | Inputs of the stages `build.link`, `asap2` and `exectarget` |
| Out | Flash tool | Hex file |
| Out | Calibration tool | A2L file and hex file |
| Out | Debugger | ELF file or the debugger files |
| Out | Checks after the build | ELF file; the reports go to `_neolog/mtp` |

##### Scheduling
Does not apply to the folder. The program in it runs in the ECU, but its tasks are described in the topic [OS and Scheduling](../../../09_OS-and-Scheduling/README.md).

##### AUTOSAR mapping
| Work product (TR_Methodology) | File |
|---|---|
| ECU executable (3.6.2.21) | ELF and hex file. AUTOSAR leaves the format open. |
| Map of the ECU executable (3.6.2.22) | Map file |
| A2L file (3.6.2.23) | A2L file. The format is defined by ASAM. |
| ECU software delivered (3.6.2.2) | The set of files that is handed out together |

##### Related topics
- [Post-Build](../../../07_Post-Build/README.md): how the hex and the A2L file are made
- [Compiler and Linker](../../../06_Compiler-and-Linker/README.md): link steps and map file
- [Simulation and CI](../../../17_Simulation-and-CI/README.md): the checks on the model
- Intermediates: [_neogen](01_generated_intermediates.md)

#### 4. Elsewhere
An open toolchain ends with an ELF file, a map file and a hex file too. An A2L file is needed only when an ASAM calibration tool is used.

### Summary Section
<!-- Written by me, from memory, after practising. -->
