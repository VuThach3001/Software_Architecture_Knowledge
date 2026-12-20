---
id: ecu-architecture-overview-n-02-cluster-package-module-group-function-hierarchy
title: Cluster, package, module, group, function component
kind: concept
packages: [NeoAirMod, Mem, NeoBSMM, NeoDELib, root_files]
sources:
  spec:
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "Architecture - Overview of Software Layers (detailed view)" }
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "3.1, 3.3" }
  code:
    - { package: root_files, path: "ProjectComponents.json" }
    - { package: NeoAirMod, path: "NeoAirMod", symbols: [NeoAirMon, NeoCrCsV_Mon] }
    - { package: Mem, path: "Mem/NvM" }
status: reviewed
---

# Cornell Notes

## Topic: Cluster, package, module, group, function component

### Cue Column
- Which of the five levels exists only in this knowledge base and not in the component list?
- What are the class codes `NeoBC`, `NeoMC`, `NeoGC`, `NeoFC` and `NeoSC`, and which one holds files directly?
- Which level is the smallest versioned unit?
- Why does `NeoAirMod/NeoCrCsV_Mon/` not sit inside a `NeoAirMon/` folder on disk?
- What lives in a folder whose name starts with `__`?
- What do the suffixes `-ARB`, `-ARA`, `-B` and `-P` on a function-component class mean?
- Roughly how many modules, groups and function components does the package have?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  L["Layer, e.g. Services"] --> G["Functional group, e.g. Memory Services"]
  G --> M["BSW module, e.g. NvM"]
  M --> F["Files: sources, headers, description"]
```
*AUTOSAR's own nesting: layers contain functional groups, groups contain modules, a module is delivered as files.*

AUTOSAR nests its basic software in three steps: layers, functional groups inside a
layer ("Memory Services", "Communication Drivers") and modules inside a group
(EXP_LayeredSoftwareArchitecture, detailed view). A module is the unit that is
specified, configured and delivered. The BSW module description template allows one
module to have several implementations (TPS_BSWModuleDescriptionTemplate 3.3), and its
use cases treat a set of modules delivered together as a *BSW cluster* (3.1). Application software is
nested differently, through compositions of software components (general topic:
[Software Components and VFB](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/)).

A production workspace needs one hierarchy that covers *both* worlds plus tools and
configuration, and that maps onto folders, versions and the build. The reference
package uses its own.

#### 2. In the Reference Package

![The six levels from cluster to artifact, lighting up one after another](assets/02_cluster_package_module_group_function_hierarchy-zoom.svg)

*Follow the highlight: each step is one level of containment, ending in the files of one function component. The strip at the bottom shows what is left of the hierarchy on disk.*

##### The levels
| Level | Class code | Count | What it is |
|---|---|---|---|
| Cluster | none | 21 | A domain grouping of **this knowledge base** (`architecture.toml`) |
| Package | `NeoBC` (also `NeoBX`, `NeoCC`, `NeoCEL`, `NeoBC_MO`, `NeoGENC`, `NeoIC`, `NeoAC`) | 141 top-level entries, 118 `NeoBC` | One folder at the workspace root, versioned as a whole |
| Module | `NeoMC` | 142 | A sub-domain inside a package, e.g. `NeoAirMon` in `NeoAirMod` |
| Group | `NeoGC` | 223 | An optional level that bundles related function components |
| Function component | `NeoFC` and variants | about 1,300 plain `NeoFC`, about 2,350 with all variants | The smallest versioned unit; one folder on disk |
| Artifact | `SWSRC`, `SWHDR`, `TDATA`, … | about 24,300 | One typed file |

The component list `ProjectComponents.json` starts at one project root entry, then the
package entries, and nests the rest. Containment is flexible: a package may hold
function components directly (380 times), or through modules and groups; a module may
hold groups or function components; a group holds function components. A shared
container of class `NeoSC` (299 of them) sits next to function components at package,
module or group level and holds files that belong to the container itself — mostly
shared headers and descriptions.

> [!NOTE]
> **Cluster** is not a level of the component list. It is how this knowledge base
> groups the packages into 21 domains for the atlas and the layer map
> ([03 Layer map](03_layer_map_of_all_packages.md)).

##### Variants of the function-component class
- `NeoFC-ARB` — a function component that is an **AUTOSAR basic-software module**
  (`NvM`, `BswM`, `CanTp`, `neo_MemLib`; 391 of them).
- `NeoFC-ARA` — a function component that is an **AUTOSAR application** part with a
  software-component description (75).
- `-B` and `-P` — a component split into two delivered parts, for example `NvM` as
  `NeoFC-ARB-B` (code, generator, templates) and `NeoFC-ARB-P` (parameter definition and preset
  values). The letters probably stand for base and parameter or partial part (to verify).
- `NeoBCC`, `NeoMCC`, `NeoGCC`, `NeoFCC`, `NeoFCC-AR` — the **project-configuration counterparts** of a
  package, module, group or function component. All of them sit under the top-level
  `NeoCC : CONFIG` entry, which is the `NeoConf` folder: `NeoFCC-AR : NvM` holds `NvM_EcucValues`
  and `NvM_Cfg_SchM` (the files of `NeoConf/Mem/NvM`), `NeoFCC-AR : BswM` the `BswM` values. Their
  versions carry a project tag.

##### On disk
The folder tree is flatter than the list. Inside a package folder there is **one folder
per function component**; modules and groups have no folder of their own. Their shared
container files go into a folder named after the container with two leading
underscores:

```mermaid
flowchart LR
  P["NeoAirMod/"] --> F1["NeoCrCsV_Mon/ (NeoFC)"]
  P --> F2["NeoEGRClgLP_Mon/ (NeoFC)"]
  P --> F3["NeoAirMod_If/ (NeoFC)"]
  P --> S1["__NeoAirMod/ (NeoSC of the package)"]
  P --> S2["__NeoAirMon/ (NeoSC of the module)"]
```
*All function components are siblings on disk, whatever their module; `__` folders carry what belongs to the package or module itself.*

There are 261 such `__` folders across the workspace. `NeoAirMod/__NeoAirMod` holds the
package-level headers (`neoairmod.h`, `neoairmod_pub.h`) and description, `NeoAirMod/__NeoAirMon`
the module header `neoairmon.h`, and `NeoBSMM/__NeoBSMM` only the package's metadata file. Large
basic-software modules add sub-folders of their own for generators: `Mem/NvM/nvm/` holds
the Java generator packages `arxmlgen`, `codegen`, `forward`, `templates`, `utils` and
`validateSw`.

#### 3. Worked Example
Take `NeoAirMod` (cluster 02, Air System) and read it at every level:

```mermaid
flowchart TB
  BC["NeoBC NeoAirMod"] --> FC1["NeoFC NeoAirMod_If"]
  BC --> FC2["NeoFC NeoBstMon_Pipe"]
  BC --> MC["NeoMC NeoAirMon"]
  BC --> SC0["NeoSC NeoAirMod"]
  MC --> FC3["NeoFC NeoCrCsV_Mon"]
  MC --> FC4["NeoFC NeoEGRClgLP_Mon"]
  MC --> SC1["NeoSC NeoAirMon: neoairmon.h"]
  FC4 --> B["NeoFC-B NeoEGRClgLP_Mon"]
  FC4 --> PP["NeoFC-P NeoEGRClgLP_Mon_inl"]
```
*Part of the `NeoAirMod` tree from the component list; the package also holds axis-point and global-definition components not drawn here.*

1. **Package** `NeoAirMod`, one version for the whole folder, 42 files.
2. **Function components directly under the package**, e.g. `NeoAirMod_If` and
   `NeoBstMon_Pipe`.
3. **Module** `NeoAirMon` (air-system monitoring) with its own function components and a
   shared container whose only file is the header `neoairmon.h`.
4. **No groups** in this package. In larger packages groups appear: `NeoDELib` has five
   groups (`NeoDELibCmn`, `NeoDELibGlb`, `StdSens`, …) next to eight modules.
5. **Function component** `NeoCrCsV_Mon`: folder `NeoAirMod/NeoCrCsV_Mon/` with `neocrcsv_mon.c`, its
   description `neocrcsv_mon_neoparvar.xml`, three configuration-data files, the model-check
   result `neocrcsv_mon_mc.ulf`, and `_neospecdata.xml` / `_neospecdoc.xml`, which declare its fault
   checks for fault management and document them.
6. `NeoEGRClgLP_Mon` shows the split form: a base part with sources and headers and a second
   part `NeoEGRClgLP_Mon_inl` that only carries a specification entry.

The list tells you *ownership and version*; the disk tells you *where the file is*. When
the two disagree in depth, trust the list for structure and the disk for paths.

#### 4. Elsewhere
| Hierarchy | Levels | Versioned unit |
|---|---|---|
| Reference package | package → module → group → function component → artifact | function component, and package |
| AUTOSAR BSW | layer → functional group → module (→ BSW cluster for delivery) | module |
| AUTOSAR application | composition → component type → runnable | component type |
| Linux kernel source | subsystem → driver directory → files | the whole tree (one version) |
| Zephyr RTOS | west project → module → library | module (manifest revision) |

The pattern is common: a domain level for people, a delivery level for configuration
management, and a file level for the build.

**Related**
- General: [Layered Architecture](../../../../02_Software/19_AUTOSAR/01_Layered-Architecture/), [Software Components and VFB](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/)
- This unit: [05 Anatomy of a package](05_anatomy_of_a_package.md), [11 Artifact classes](11_artifact_classes_in_the_component_list.md)
- Atlas: [Air System cluster](../../18_Package-Atlas/02_Air-System/)

### Summary Section
<!-- Written by me, from memory, after practising. -->
