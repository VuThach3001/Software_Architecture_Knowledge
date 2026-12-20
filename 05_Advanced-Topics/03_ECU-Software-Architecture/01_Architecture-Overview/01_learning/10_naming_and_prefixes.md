---
id: ecu-architecture-overview-n-10-naming-and-prefixes
title: Naming and prefixes
kind: concept
packages: [Mem, NeoBswLib, NeoSftyHw, Mcal, NeoAirMod, NeoDELib, NeoBSMM]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.1, 5.1.2, 7.1.6" }
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "3.3" }
  code:
    - { package: Mem, path: "Mem/neo_MemLib" }
    - { package: NeoBswLib, path: "NeoBswLib/neom_RstExtn" }
    - { package: NeoSftyHw, path: "NeoSftyHw" }
    - { package: Mcal, path: "Mcal/Wdg" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon" }
status: reviewed
---

# Cornell Notes

## Topic: Naming and prefixes

### Cue Column
- How does AUTOSAR form a module implementation prefix, and when does it add a vendor ID and an API infix?
- What do the prefixes `neo_`, `neof_` and `neom_` mark in the reference package, and how many modules carry each?
- Why does a folder start with `__`?
- How do you read an application name such as `NeoEGRClgLP_Mon` or `NeoCrCsV_Mon`?
- Which suffixes mark coordinators, monitors, device drivers and virtual devices?
- Why is the C file of `NeoEGRClgLP_Mon` called `neoegrclglp_mon.c`, but the C file of `NvM` `NvM_Init.c`?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  MA["Module abbreviation Ma, e.g. Eep"] --> MIP["Implementation prefix Mip = Ma or Ma_vi_ai"]
  MIP --> F["Files: Mip.c, Mip_Ie.c, Mip.h"]
  MIP --> A["APIs: Mip_Init, Mip_MainFunction"]
  MIP --> D["Macros and errors: MIP_..., MIP_E_..."]
```
*One prefix rules every name of a BSW module: files, functions, macros and error codes.*

AUTOSAR derives every identifier of a BSW module from one prefix. The *module
abbreviation* `<Ma>` comes from the list of BSW modules (`NvM`, `CanIf`, `EcuM`); the
*implementation prefix* `<Mip>` is `<Ma>`, or `<Ma>_<vi>_<ai>` with the vendor ID and a
vendor API infix when several implementations must coexist (SWS_BSWGeneral 5.1.1;
TPS_BSWModuleDescriptionTemplate 3.3 explains why: unique C symbols for several
implementations on one ECU). File names follow `<Mip>[_<Ie>].*` and are case-sensitive
(5.1.2); macros, status values and error codes are written `<MIP>_<SN>` and
`<MIP>_E_<EN>` in capitals (7.1.6). General topic:
[BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/).

#### 2. In the Reference Package

```mermaid
flowchart TD
  N{"Read the name"}
  N -->|"AUTOSAR abbreviation: NvM, BswM, CanTp"| S["Standard module, prefix = Ma"]
  N -->|"Ma_vi_infix: Wdg_vi_CoreSys"| V["Standard module with vendor ID and infix"]
  N -->|"neo_..."| R["Vendor BSW module or AUTOSAR add-on"]
  N -->|"neof_..."| RF["Vendor safety-function module, NeoSftyHw"]
  N -->|"neom_..."| RM["Vendor module, one case: neom_RstExtn"]
  N -->|"__Name"| C["Container folder of a package or module"]
  N -->|"Abbreviation_Suffix: NeoCrCsV_Mon"| AP["Application or device function component"]
```
*A decision tree for any folder or module name in the workspace.*

##### Basic software
| Pattern | Count | Examples | Meaning |
|---|---|---|---|
| AUTOSAR abbreviation | dozens | `NvM`, `MemIf`, `BswM`, `Adc`, `CanTp` | Standard module; prefix equals abbreviation |
| `<Ma>_<vi>_<ai>` | 1 seen | `Wdg_<vi>_CoreSys` in `Mcal/Wdg` | Vendor ID and API infix: the MCAL watchdog driver is named this way, as AUTOSAR allows for drivers that may exist in several implementations (reason to verify) |
| `neo_` | about 150 module folders, about 5,500 files | `neo_MemLib`, `neo_BswSrv`, `neo_OsArSchedExtn`, `neo_BswM_ConfigTools` | The supplier's own BSW modules: extensions, adapters, platform services, generators |
| `neof_` | 31 module folders, all in `NeoSftyHw` | `neof_NeoSftyHw_ExtWdg`, `neof_NeoSftyHw_MemTestRam` | Hardware-safety functions (prefix meaning to verify) |
| `neom_` | 1 | `NeoBswLib/neom_RstExtn` | A reset extension (prefix meaning to verify) |

The vendor prefix behaves like an AUTOSAR module abbreviation: `neo_MemLib` names its
files `neo_MemLib_*.c` and its functions `neo_MemLib_…`. Java generator packages use the
same name in lower case without underscores (`rbamembckp`), and Java classes in
camel case (`NeoMemBckpAction`).

> [!NOTE]
> In this knowledge base the vendor prefixes are used as names only. What the letters
> stand for is not needed to read the code and is not written here.

##### Application and device encapsulation
Function names are compact abbreviations in mixed case, joined by underscores:
`<Object>_<Role>`. `NeoEGRClgLP_Mon` reads *EGR cooling, low pressure, monitoring*;
`NeoCrCsV_Mon` *crank-case ventilation, monitoring* (our reading); `NeoBstCtl` *boost control*, `NeoBstSet`
*boost setpoint*. Common role suffixes:

| Suffix | Meaning | Where |
|---|---|---|
| `_Co`, `_DDCo` | coordinator | application (27 `_Co` components) |
| `_Mon` | monitoring | application, safety |
| `_Corr`, `_Adpr` | correction, adapter | application |
| `_GlbDef`, `_Axispoints` | global definitions, shared axis points (data only) | most application packages |
| `_DD` | device driver: electrical side of a sensor or actuator (to verify) | device encapsulation (29) |
| `_VD` | virtual device: physical side (to verify) | device encapsulation (26) |
| `_Proc`, `_Proc_Ini` | process: cyclic and initialisation | function names in `_pub.h` |

Package names reuse the same vocabulary: `Ctl` control, `Set` setpoint, `Mod` model,
`Est` estimation, `Dev` devices, `Lib` library, `Srv` services, `Bas` base, `Apl`
application part, `Dia` diagnosis, `Mngt` management.

Names are short because they are used everywhere at once: as C identifiers, as file
names, as labels in descriptions and A2L files, and in the schedule. A process name such
as `NeoEGRClgLP_Mon_Proc` appears in the C source, in the `_pub.h`, in the `.neosched` schedule
and in the generated task file; a consistent abbreviation makes all four findable with
one search. The cost is a vocabulary to learn — which is what the tables above and the
glossary of this knowledge base are for.

##### Case in file names
Legacy application files are **lower-case** versions of the function name
(`NeoEGRClgLP_Mon` → `neoegrclglp_mon.c`, `_pub.h`, `_neoparvar.xml`). BSW files keep the
**prefix case** (`NvM_Init.c`, `neo_MemLib_Cfg.h`). Since AUTOSAR forbids two files that
differ only in case (SWS_BSWGeneral 5.1.2), the two styles do not collide.

#### 3. Worked Example
Decode four names you meet in one search result:

1. `Mem/neo_MemLib/neo_MemLib_Cfg_SchM.h_tpl` — package `Mem`, vendor module `neo_MemLib`,
   a template (`_tpl`) for the project's exclusive-area header (`_Cfg_SchM.h`): copy it to
   `NeoConf/Mem/neo_MemLib`.
2. `Mcal/Wdg/Wdg_<vi>_CoreSys_Prv.h` — MCAL watchdog driver with vendor ID and infix
   `CoreSys`, private header.
3. `NeoSftyHw/neof_NeoSftyHw_MemTestRam` — a safety-hardware function module testing RAM.
4. `NeoAirMod/__NeoAirMon/neoairmon.h` — container folder of module `NeoAirMon` in package `NeoAirMod`, its
   aggregate header.

Each decoding uses three pieces: the prefix (who owns the name), the body (what it is
about) and the suffix (its role or file type). See
[08 Header suffix roles](08_header_suffix_roles.md) and
[11 Artifact classes](11_artifact_classes_in_the_component_list.md) for the last piece.

#### 4. Elsewhere
| Convention | Reference package | Elsewhere |
|---|---|---|
| Module prefix on every symbol | `NvM_`, `neo_MemLib_` | C libraries: `pthread_`, `HAL_` (STM32 HAL), `k_` (Zephyr) |
| Vendor namespace | `neo_`, `neof_`, `neom_` | AUTOSAR vendor ID and infix; reverse-domain names in Java |
| Short mixed-case abbreviations | `NeoEGRClgLP_Mon` | Hungarian-like signal names in model-based teams |
| Private marker | `_Prv`, `_priv`, `__` folders | `_internal.h`, leading underscore in Python |

A practical habit follows from all of this: when you meet an unknown name, search the
workspace case-insensitively for its body without prefix or suffix. The hits show the
owning package, the files of every role and, in `_neogen`, where the build uses it.

**Related**
- General: [BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/)
- Track: [11 Basic Software](../../11_Basic-Software/), [12 Application Software](../../12_Application-Software/), [18 Package Atlas](../../18_Package-Atlas/)
- This unit: [02 Hierarchy](02_cluster_package_module_group_function_hierarchy.md), [08 Header suffix roles](08_header_suffix_roles.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
