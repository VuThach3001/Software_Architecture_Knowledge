---
id: ecu-architecture-overview-n-01-what-the-reference-package-is
title: What the reference package is
kind: concept
packages: [NeoConf, NeoGConf, Rte, NeoOs, Mcal, NeoAirMod, root_files]
sources:
  spec:
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "Architecture - Overview of Software Layers; Introduction - Scope and Extensibility" }
    - { release: R19-11, document: TR_Methodology, section: "2.6, 2.7" }
  code:
    - { package: root_files, path: "ProjectComponents.json" }
    - { package: NeoConf, path: "NeoConf" }
    - { package: NeoAirMod, path: "NeoAirMod" }
status: reviewed
---

# Cornell Notes

## Topic: What the reference package is

### Cue Column
- In one sentence: what kind of software is the reference package, and for which ECU?
- Which three AUTOSAR layers does it contain, and what does it add that AUTOSAR does not define?
- About how many package folders, files and C sources does the workspace hold?
- Which file is the "table of contents" of the whole package?
- Name the five build folders at the root and what each one holds.
- Why is most of the application *not* written as AUTOSAR software components?
- Which unit of this track would you open to learn about the OS? About configuration? About one package?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  APP["Application layer: software components"]:::app
  RTE["Runtime Environment (RTE)"]:::rte
  BSW["Basic Software: services, ECU abstraction, MCAL, complex drivers"]:::svc
  MCU["Microcontroller"]:::os
  APP --> RTE --> BSW --> MCU
  classDef app fill:#cfe8ff,stroke:#333
  classDef rte fill:#ffe4b3,stroke:#333
  classDef svc fill:#e6d9ff,stroke:#333
  classDef os fill:#e0e0e0,stroke:#333
```
*AUTOSAR Classic in its top view: three software layers on one microcontroller. Every later diagram refines one of these boxes.*

AUTOSAR Classic describes an ECU's software as an application layer, a runtime
environment and basic software running on one microcontroller; the basic software is
split further into services, ECU abstraction, microcontroller abstraction and complex
drivers (EXP_LayeredSoftwareArchitecture, "Overview of Software Layers"). The same
document says that standard modules may be *extended* and that non-standard code
enters as complex drivers, but that no further layers may be added ("Scope and
Extensibility"). The methodology then describes how such software is produced:
basic-software modules are developed once (TR_Methodology 2.6), then configured,
generated and built for one ECU (2.7).

A real production ECU software is that picture plus everything a standard leaves open:
the supplier's own modules, a large body of function software written long before
AUTOSAR, model-based code generators, project configuration, tool settings and a build
system. The general topic is `02_Software/19_AUTOSAR`; start with
[Layered Architecture](../../../../02_Software/19_AUTOSAR/01_Layered-Architecture/).

#### 2. In the Reference Package

```mermaid
flowchart LR
  subgraph ROOT["Workspace root"]
    PK["~130 package folders: NeoAirMod, Mem, NeoOs, Rte ..."]
    CF["NeoConf and NeoGConf: project configuration"]
    RF["Root files: ProjectComponents.json, tool pinning, build.log"]
  end
  subgraph BUILD["Build folders"]
    OUT["_neoout: generated configuration code"]
    FWD["_neofwd: forwarded values"]
    GEN["_neogen: build intermediates"]
    BIN["_bin: ELF, hex, A2L"]
    LOG["_neolog: logs"]
  end
  PK --> OUT
  CF --> OUT
  OUT --> GEN
  FWD --> OUT
  GEN --> BIN
  GEN --> LOG
```
*Read it left to right: sources and configuration at the root feed the build folders; only `_bin` holds deliverables.*

##### What it is
The reference package is the complete software workspace of a production
**engine-control ECU**. The package names point to a diesel engine with exhaust
after-treatment: there are packages for glow plugs (`NeoGlwSys`), the particulate filter
(`NeoPFlt`), SCR urea dosing (`NeoSCRCtl`, `NeoDosCpt`) and a NOx storage catalyst (`NeoNSC`)
(diesel inferred from these names). The basic software follows AUTOSAR Classic: an
AUTOSAR OS (`NeoOs`), an RTE (`Rte`), MCAL drivers (`Mcal`), memory, communication,
diagnostic and mode-management stacks. The microcontroller is multi-core: the OS
configuration `NeoConf/NeoOs/Os/Os_EcucValues.arxml` sets `OsNumberOfCores` to 6, and the
task files under `_neogen/neobuild/filegroup/src_files/rtegen` carry core numbers 0 to 5 in their
names (details in [09 OS and Scheduling](../../09_OS-and-Scheduling/)).

##### Size
| Measure | Value |
|---|---|
| Package folders at the workspace root | about 130 |
| Top-level entries in `ProjectComponents.json` | 141 (118 of class `NeoBC`) |
| Files inside package folders | about 22,700 |
| C sources / headers / ARXML in package folders | 5,510 / 4,914 / 1,203 |
| Files in `_neoout` after the configuration process | about 7,250 |
| Clusters / packages in this knowledge base (`architecture.toml`) | 21 / 131 (+ 10 workspace-folder entries) |

##### What it adds to AUTOSAR
- **Vendor modules** with the prefix `neo_` sit next to the standard modules, inside
  the same packages (`Mem` holds `NvM`, `MemIf`, `Fee`, `Fls` and twelve `neo_…` modules).
  See [10 Naming and prefixes](10_naming_and_prefixes.md).
- **A legacy application.** Most function software is organised as *processes*
  described by parameter-and-variable files, not as AUTOSAR software components:
  the application clusters hold about 710 `*_neoparvar.xml` descriptions but only 23
  software-component descriptions (`*_SWCD.arxml`). See
  [07 Anatomy of an application component](07_anatomy_of_an_application_component.md).
- **A device-encapsulation layer** between IO services and the application (cluster 08).
  See [03 Layer map](03_layer_map_of_all_packages.md).
- **Model-generated code** from ASCET and Simulink models, and a large configuration
  and data generation step before the compiler runs. See
  [04 Three kinds of code](04_three_kinds_of_code.md).
- **Tooling** in the workspace: Java generators, templates, tool configuration
  (`NeoTOOLCONF`), simulation support (`NeoSIL_Tools`, `NeoVecuSup`, `NeoVBsw`).

##### The table of contents
`ProjectComponents.json` at the root lists every component: project → packages →
modules and groups → function components → typed artifacts, each with a version. It is
the closest thing to a bill of materials and is read by the build. Its levels are the
subject of [02 Hierarchy](02_cluster_package_module_group_function_hierarchy.md), its
artifact classes of [11 Artifact classes](11_artifact_classes_in_the_component_list.md).

> [!NOTE]
> This knowledge base never names the project, its customer or its supplier. It is
> always "the reference package"; customer-specific package names are written with
> `Cust` (cluster 19).

##### How this track is organised

```mermaid
flowchart LR
  U01["01 Overview"] --> U02["02 Workspace and build"]
  U02 --> U03["03 Configuration process"] --> U05["05 Code generation"]
  U02 --> U04["04 Description formats"] --> U05
  U05 --> U06["06 Compiler and linker"] --> U07["07 Post-build"]
  U01 --> U08["08 Startup and shutdown"] --> U09["09 OS and scheduling"] --> U10["10 RTE and legacy processes"]
  U10 --> U11["11 Basic software"]
  U10 --> U12["12 Application software"]
  U11 --> U13["13 End-to-end flows"]
  U12 --> U13
  U13 --> U14["14 Multicore and variants"] --> U15["15 Integration recipes"]
  U15 --> U16["16 Tool inventory"] --> U17["17 Simulation and CI"]
  U01 -.-> U18["18 Package atlas"]
```
*Two strands leave this unit: the build chain (02–07) and the run-time view (08–13); the atlas (18) is the reference you return to.*

<details><summary>Every unit of the track, one line each</summary>

| Unit | What it answers |
|---|---|
| [02 Workspace and Build Pipeline](../../02_Workspace-and-Build-Pipeline/) | How the workspace becomes ELF, hex and A2L |
| [03 Configuration Process](../../03_Configuration-Process/) | How parameter definitions and values become configuration code |
| [04 Description Formats](../../04_Description-Formats/) | ARXML kinds, parameter/variable descriptions, A2L |
| [05 Code Generation](../../05_Code-Generation/) | RTE, OS, MemMap, data and message headers |
| [06 Compiler and Linker](../../06_Compiler-and-Linker/) | Compiler options, linker file from the memory layout |
| [07 Post-Build](../../07_Post-Build/) | A2L, hex merge, checksums |
| [08 Startup and Shutdown](../../08_Startup-and-Shutdown/) | From reset to the first task |
| [09 OS and Scheduling](../../09_OS-and-Scheduling/) | Tasks, cores, schedule |
| [10 RTE and Legacy Processes](../../10_RTE-and-Legacy-Processes/) | How processes become runnables |
| [11 Basic Software](../../11_Basic-Software/) | Every BSW stack in the package |
| [12 Application Software](../../12_Application-Software/) | Air, fuel, combustion, exhaust, torque |
| [13 End-to-End Flows](../../13_End-to-End-Flows/) | One signal or request through all layers |
| [14 Multicore and Variants](../../14_Multicore-and-Variants/) | Partitions, cores, variant switches |
| [15 Integration Recipes](../../15_Integration-Recipes/) | How to add or change something |
| [16 Tool Inventory](../../16_Tool-Inventory/) | Every tool the build uses |
| [17 Simulation and CI](../../17_Simulation-and-CI/) | Virtual ECU and continuous integration |
| [18 Package Atlas](../../18_Package-Atlas/) | One page per package, by cluster |

</details>

#### 3. Worked Example
Follow one physical quantity through the package to see the layers at work: a boost
pressure measured by an analogue sensor.

```mermaid
sequenceDiagram
  participant MC as Mcal (Adc)
  participant IO as NeoIoSrv (IO services)
  participant DE as NeoAirSnsr (device encapsulation)
  participant AP as NeoAirMod / NeoBstCtl (application)
  participant FM as NeoDSMBas (fault management)
  MC->>IO: raw conversion result
  IO->>DE: voltage with IO diagnosis status
  DE->>AP: physical pressure with signal quality
  DE->>FM: sensor fault reported
  AP->>AP: model and closed-loop control
```
*Layer-level path only; the exact functions and tasks are traced in 13 End-to-End Flows (to verify there).*

The MCAL converts the voltage; IO services add electrical diagnosis; the device
encapsulation turns volts into a pressure, checks plausibility and reports faults to
fault management; the air-system functions use the pressure in their models and
controllers. Every hop is a different cluster, and each one has its own page in the
[package atlas](../../18_Package-Atlas/).

#### 4. Elsewhere
| Aspect | Reference package | A small open AUTOSAR-like project |
|---|---|---|
| Basic software | Supplier stack plus `neo_` extensions | A handful of hand-written drivers and services |
| Application | Legacy processes, some SWCs, model-generated code | A few hand-written components |
| Configuration | ARXML values, generators, about 7,000 generated files | Header files edited by hand |
| Build | Two phases: configuration about 49 min, software build about 57 min | One `make` or CMake run |

The layering is the same; the difference is scale and how much is generated. An
open toolchain that wants to rebuild such an ECU is discussed in
`06_Product_Concepts/01_Open-Toolchain-ECU-Platform`.

**Related**
- General: [AUTOSAR Layered Architecture](../../../../02_Software/19_AUTOSAR/01_Layered-Architecture/), [Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/)
- Next in this unit: [02 Hierarchy](02_cluster_package_module_group_function_hierarchy.md), [03 Layer map](03_layer_map_of_all_packages.md)
- Build view: [From sources to a flashable image](../../02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
