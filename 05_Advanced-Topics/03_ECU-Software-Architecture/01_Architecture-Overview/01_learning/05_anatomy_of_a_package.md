---
id: ecu-architecture-overview-n-05-anatomy-of-a-package
title: Anatomy of a package
kind: concept
packages: [Mem, NeoAirMod, NeoBSMM, Mcal, NeoConf, configuration_output, root_files]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1, 5.1.2, 5.1.4" }
    - { release: R19-11, document: TR_Methodology, section: "2.6.3" }
  code:
    - { package: Mem, path: "Mem/__Mem/Mem_MetaInfo.yaml" }
    - { package: NeoAirMod, path: "NeoAirMod/__NeoAirMod" }
    - { package: NeoBSMM, path: "NeoBSMM" }
    - { package: NeoConf, path: "NeoConf/Mem/NvM" }
status: reviewed
---

# Cornell Notes

## Topic: Anatomy of a package

### Cue Column
- What four places in the workspace together make up "a package"?
- What is inside a package folder besides function-component folders?
- What does a `<Package>_MetaInfo.yaml` record?
- Why does `NeoConf/Mem` exist but `NeoConf/NeoAirMod` does not?
- How large is a typical package, and which packages are the giants?
- Five steps to get oriented in a package you have never opened.

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph DEV["Delivered by the module developer"]
    C["Code"]
    D["Description"]
    P["Configuration definition"]
    G["Generator"]
  end
  subgraph INT["Added in integration"]
    V["Project values"]
    O["Generated output"]
  end
  P --> V --> G --> O
```
*AUTOSAR's view of a deliverable: what the developer ships once, and what the integrator adds per ECU.*

AUTOSAR specifies what a basic-software module is delivered with: its documentation, a
module description in ARXML, implementation sources and headers, and optional link-time
and post-build configuration sources (SWS_BSWGeneral 5.1.2, 5.1.4); it deliberately does
not define the full file structure (5.1). The methodology adds the configuration
definition and the generator a module needs so that an integrator can configure it
(TR_Methodology 2.6.3). A package in a production workspace bundles several such
modules or functions and must also say which version it is, what it contains and where
its project-specific parts live. General topic:
[BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/).

#### 2. In the Reference Package
A package is spread over four places. Only the first is the package folder itself.

```mermaid
flowchart TB
  subgraph PF["1 Package folder, e.g. Mem/"]
    FC["One folder per function component: NvM/, Fee/, neo_MemLib/ ..."]
    SC["__Mem/: package container, Mem_MetaInfo.yaml"]
  end
  subgraph CL["2 Component list"]
    E["Entry NeoBC Mem with version and children"]
  end
  subgraph CF["3 Project configuration"]
    V["NeoConf/Mem/NvM/NvM_EcucValues.arxml and project-filled headers"]
  end
  subgraph OUT["4 Generated output"]
    O["_neoout/NvM_Cfg.c ... and _neogen/neobuild"]
  end
  E -.->|"describes"| PF
  PF -->|"definitions, generators"| OUT
  CF -->|"values"| OUT
```
*To understand one package, read all four boxes: the folder, its entry in the component list, its project configuration and what the build makes of it.*

##### 1. The package folder
- **Function-component folders**, one per function component, all siblings (see
  [02 Hierarchy](02_cluster_package_module_group_function_hierarchy.md)). In a BSW package
  these are modules: `Mem/NvM`, `Mem/Fee`, `Mem/neo_MemLib`. In an application package
  they are functions: `NeoAirMod/NeoCrCsV_Mon`.
- **Container folders** `__<Package>` and `__<Module>` for files that belong to the
  package or a module as a whole: package-level headers (`NeoAirMod/__NeoAirMod/neoairmod.h`,
  `neoairmod_pub.h`), a package-level description (`neoairmod_neoparvar.xml`) and, in BSW
  packages, a metadata file.
- **Metadata.** `Mem/__Mem/Mem_MetaInfo.yaml` gives the package name, a human label
  ("Memory Services"), the product domain it belongs to, a version (major, minor, patch)
  and optional customer or generation alternatives. There are 119 `*_MetaInfo.yaml`
  files, all one level below a package folder: in package containers (`__Mem`) and in
  BSW module folders (`NvM/NvM_MetaInfo.yaml`).

##### 2. The entry in the component list
`ProjectComponents.json` holds the package with its version and the full tree of
children down to every artifact. It is the authority for *what belongs to the package*:
a file in the folder that is not listed is not part of the delivery (to verify how the
build treats such files).

##### 3. Project configuration
A configurable package has a counterpart folder in `NeoConf`: `NeoConf/Mem/NvM/` holds the
project's `NvM_EcucValues.arxml` and `NvM_Cfg_SchM.h`, the exclusive-area header the
project fills from the template `Mem/NvM/NvM_Cfg_SchM.h_tpl`. Of the 88 folders in `NeoConf`,
58 carry the name of a package; the others group project configuration that belongs to
no single package, such as `NeoOsShell` (the process schedule) or `Common`.
Pure application packages like `NeoAirMod` have none: their configuration data travels in
`_confdata.xml` files inside the package. See
[09 Where configuration lives](09_where_configuration_lives.md).

##### 4. Generated output
The configuration process writes the package's generated code and reports into `_neoout`
(for the memory stack 76 files named after its modules: `NvM_Cfg.c`, `Fee_Cfg.h`,
`MemIf_Cfg.h`, reports, …), the
software build adds RTE, MemMap and data headers in `_neogen/neobuild`.

##### Three packages compared
| | `NeoAirMod` | `NeoBSMM` | `Mem` |
|---|---|---|---|
| Cluster, layer | 02, application | 15, services | 14, services |
| Files | 42 | 97 | 766 |
| Main file types | 21 `.xml`, 14 `.h`, 5 `.c`, 2 `.ulf` | 27 `.h`, 26 `.c`, 22 `.xpt` | 237 `.c`, 206 `.h`, 124 `.java`, 79 `.ftl`, 46 `.arxml` |
| Function-component folders | 9 | 2 (`BswM`, `neo_BswM_ConfigTools`) | 16 (4 AUTOSAR, 12 `neo_`) |
| Container folders | `__NeoAirMod`, `__NeoAirMon` | `__NeoBSMM` | `__Mem` |
| `NeoConf` counterpart | none | `NeoConf/NeoBSMM` | `NeoConf/Mem` |

Across the 131 package folders the median size is about 75 files; the smallest has two,
the largest are `Mcal` (about 1,700 files), `NeoSrvLibs` (about 1,200) and `NeoDELib` (about
930). Size follows the kind of content: generators and many hardware variants make BSW
packages large, one-function application packages stay small.

> [!TIP]
> The package name is not always the AUTOSAR module name: `NeoBSMM` holds `BswM`, `NeoESM`
> holds `EcuM`, and `NeoDSMBas` holds the fault-management modules behind `Dem`, `FiM`
> and `Det`. Look up the mapping in
> `architecture.toml` (`autosar = [...]`) or the atlas page.

#### 3. Worked Example
Get oriented in `Mem` in five steps:

```mermaid
flowchart LR
  S1["1 Read __Mem/Mem_MetaInfo.yaml"] --> S2["2 List the module folders"]
  S2 --> S3["3 Find NeoBC Mem in ProjectComponents.json"]
  S3 --> S4["4 Open NeoConf/Mem"]
  S4 --> S5["5 List _neoout/NvM_* and friends"]
```
*Folder, list, configuration, output: the same order works for any package.*

1. The metadata gives the label ("Memory Services"), the version and the product domain.
2. The folders show the AUTOSAR stack `NvM` → `MemIf` → `Fee` → `Fls`, plus vendor
   modules for backups, diagnosis, a shared memory library, NvM adaptation and flash
   variants for several device families (`neo_Fls<Device>`).
3. The component list shows that `NvM` is a `NeoFC-ARB` split into a code part and a
   parameter part, with Java generator packages and FreeMarker templates as artifacts.
4. `NeoConf/Mem` has nine folders, one per configured module. Most hold the module's
   `_EcucValues.arxml` and its `_Cfg_SchM.h`; `neo_EepAdaptDGS` carries only configuration
   data and the SchM header, `neo_MemEcc` only a MemMap header.
5. `_neoout` shows what the generators made of it, including human-readable reports
   (`NvM_Report.txt`).

After these steps you know what the package does, which modules it has, how they are
configured and what code they add to the build — before reading one line of C. The
package's own page in the [atlas](../../18_Package-Atlas/14_Memory-Stack/) goes deeper.

#### 4. Elsewhere
| Concern | Reference package | Zephyr module | CMake component |
|---|---|---|---|
| Identity and version | `__<Pkg>/<Pkg>_MetaInfo.yaml`, component list | `zephyr/module.yml`, west manifest revision | `project(... VERSION ...)` |
| Code | Function-component folders | `src/`, `include/` | target sources |
| Configuration definition | `*_EcucParamDef_confrules.arxml` | `Kconfig` | cache variables |
| Project values | `NeoConf/<Pkg>/...` | `prj.conf` in the application | toolchain or preset files |
| Generated output | `_neoout`, `_neogen` | `build/zephyr/include/generated` | build tree |

**Related**
- General: [BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/), [ECU Configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/)
- This unit: [06 Anatomy of a BSW module](06_anatomy_of_a_bsw_module.md), [07 Anatomy of an application component](07_anatomy_of_an_application_component.md), [11 Artifact classes](11_artifact_classes_in_the_component_list.md)
- Track: [02 Workspace and Build Pipeline](../../02_Workspace-and-Build-Pipeline/), [18 Package Atlas](../../18_Package-Atlas/)

### Summary Section
<!-- Written by me, from memory, after practising. -->
