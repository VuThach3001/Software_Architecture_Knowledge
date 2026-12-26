---
id: atlas-workspace-folders-n-01-generated-intermediates
title: "_neogen — the working folder of the software build"
kind: package
packages: [generated_intermediates, configuration_output, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.7, 2.7.8, 3.6.2.18, 3.6.2.20" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module" }
    - { package: generated_intermediates, path: "_neogen/mtp" }
status: reviewed
---

# Cornell Notes

## Topic: _neogen — the working folder of the software build

### Cue Column
- Which stage generated this header, and how do I see it from the path?
- Why is the same header in two folders?
- Which file shows the options or the inputs that a tool really received?
- What must run again after I delete `_neogen`?

### Notes Section

#### 1. Essence
A build does not go from source to image in one step. In between are generated sources, objects, option files and lists of
files. Such **intermediates** can always be made again, so they do not belong under version control. A good build keeps them apart from
the inputs and sorts them by the step that wrote them. General topic: [Compilers / GCC](../../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md).

#### 2. In the Reference Package

##### Purpose
`_neogen` is the workbench table of phase 2, the software build. Each stage puts its results here, and the next stage takes them from here.

| Question | Answer |
|---|---|
| Who writes it? | The software build. The scripts after the build add one folder. |
| In which stage? | Phase 2, all stages |
| Who reads it? | The later stages of phase 2, the checks after the build, and you when you search for an error |
| May I edit it? | No. The next build replaces your change. Change the input or the generator. |
| May I delete it? | Yes. Then phase 2 must run again as a full rebuild, and after it the model export if you need its folder. Phase 1 is not needed. |

##### Position
Cluster *Workspace Folders*. It lies between the inputs and the deliverables.

```mermaid
flowchart LR
  A["Package folders,<br/>NeoConf"] --> N["_neogen<br/>one folder per stage"]
  B["_neoout<br/>from phase 1"] --> N
  N --> C["compile"]
  C --> N
  N --> L["link and<br/>post-build"]
  L --> N
  L --> W["_bin"]
  N -.-> M["Checks after<br/>the build"]
  classDef out fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class A,B inp
  class N out
  class C,L,W,M oth
```
*The stages read from `_neogen` and write back to it. The link and the stages after it also write their results to `_bin`.*

##### Folder tree
The first level of `_neogen/neobuild` has two folders with a different order.

| Folder | Order | Content |
|---|---|---|
| `filegroup/includes/<stage>` | By stage | Headers that the stage generated or collected |
| `filegroup/src_files/<stage>` | By stage | Generated C and assembler files |
| `filegroup/objects`, `filegroup/depends` | By source file | One object and one dependency file per compiled unit |
| `filegroup/compiler`, `filegroup/linker` | By compile group | Lists of sources and objects, option files, archives |
| `module/<stage>` | By stage | Working folder of the tools: input lists, templates, results before the last step |

Beside `neobuild` there is `_neogen/mtp`. The model export after the build keeps its disassembly of the program there.

##### Files by role
| Problem | Open first |
|---|---|
| A header is not found, or the wrong one is used | `filegroup/includes/<stage>`, in the order of the include path |
| Which options does the compiler get? | The option file of the compile group in `filegroup/compiler/opt` |
| A MemMap header reports an unknown section | The header of the module in `filegroup/includes/armemmap` |
| Did my ARXML file reach the RTE generator? | The file lists in `module/rtegen` |
| How does the body of an OS task look? | `filegroup/src_files/rtegen` |
| Where does the linker place a section? | The linker files `*.lcf` in `module/build` |
| A label has no address in the A2L file | The address tables `*.adx` in `module/asap2` |

##### Configuration and generated output
Nothing is configured here. But some files are **copies**, and this is a common trap:

| Folder | Copy of |
|---|---|
| `includes/project` | Headers from the package folders |
| `includes/corecfg` | Headers from `_neoout` |

The compiler reads the copy. If you change the original by hand and compile only one file, the old text is still used. The copy is renewed
when the stage that collects the headers runs again.

> [!WARNING]
> A search over the whole workspace finds such a header twice. Edit the one in the package folder, never the one below `_neogen`.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Package folders, `NeoConf` | Sources, headers, descriptions |
| In | `_neoout` | Configuration code and descriptions from phase 1 |
| Out | `_bin/neobuild` | Results of the link and of the stages `asap2` and `exectarget`. They write there directly. |
| Out | `_neolog/neobuild` | One log folder per stage, with the same stage names |

##### Scheduling
Does not apply. The folder holds files on the disk of the build computer. Nothing in it runs in the ECU.

##### AUTOSAR mapping
AUTOSAR names the work products, but it does not say where they are on the disk.

| Work product (TR_Methodology) | Place here |
|---|---|
| OS generated code (3.6.2.18) | `includes/corepost`, `src_files/corepost` |
| ECU object code (3.6.2.20) | `filegroup/objects` |

##### Related topics
- [Workspace and Build Pipeline](../../../02_Workspace-and-Build-Pipeline/README.md): the stages in their order
- [Code Generation](../../../05_Code-Generation/README.md): what `rtegen`, `data` and `corepost` generate
- [Compiler and Linker](../../../06_Compiler-and-Linker/README.md): option files and linker files
- Next page: [_neoout](02_configuration_output.md)

#### 4. Elsewhere
Open build systems use one separate build folder for the same purpose: all generated files lie in it, and you can delete it at any time. Most of them sort it like
the source tree and not by stage.

### Summary Section
<!-- Written by me, from memory, after practising. -->
