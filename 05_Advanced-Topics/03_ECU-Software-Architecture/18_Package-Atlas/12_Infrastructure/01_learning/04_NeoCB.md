---
id: atlas-infrastructure-n-04-neocb
title: "NeoCB — application side of the customer boot block"
kind: package
packages: [NeoCB, NeoConf, NeoBootCtrl, NeoBswLib, NeoDiaApl, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.4.1" }
  code:
    - { package: NeoCB, path: "NeoCB/__NeoCB" }
    - { package: NeoCB, path: "NeoCB/FlashConfig" }
    - { package: NeoCB, path: "NeoCB/NEOCBGEN" }
    - { package: NeoCB, path: "NeoCB/NeoCBTr_Post" }
    - { package: NeoConf, path: "NeoConf/NeoCB/FlashConfig" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCB — application side of the customer boot block

### Cue Column
- What do the letters CB stand for here, and what do they not stand for?
- Why does the application need a package about a bootloader at all?
- Which folder describes the flash blocks for a project?
- Which generated inputs come from the boot control and the memory layout?
- Which packages use the headers of this one?

### Notes Section

#### 1. Essence
A **bootloader** can replace the application in flash. It is a separate program with its own
release. Still, the two programs must agree on some facts, for example how the flash is divided into
blocks and which data they exchange. The general side is in
[Bootloader and DFU](../../../../../02_Software/03_Microcontrollers/10_Bootloader-DFU/README.md).

#### 2. In the Reference Package

##### Purpose
CB stands for **customer boot block**: the flash block with the bootloader that is made for the
vehicle manufacturer. `NeoCB` is the part of this subject that lives in the application's
workspace. It has four jobs:

1. describe the flash blocks in one common format
2. generate this description for a project and compare it with the memory layout
3. hand data about a programming session over to the application
4. deliver the boot block itself as a finished hex file for the merged image

The source code of the bootloader is not here.

It is no collection of common base code, although the short name can suggest this. General types
and macros are in [NeoCel](05_NeoCel.md).

##### Position
Cluster *Infrastructure*, layer: services.

```mermaid
flowchart LR
  BC["NeoBootCtrl<br/>boot block data"] --> FC["FlashConfig<br/>generator"]
  ML["neo_MemLay<br/>memory layout"] --> FC
  V["NeoConf/NeoCB<br/>project values"] --> FC
  FC --> T["Flash block table<br/>in _neoout"]
  ML --> CK["NEOCBGEN<br/>build check"]
  V --> CK
  BC --> CK
  BB["NEOCBGEN<br/>boot block hex file"] --> PB["Post-build:<br/>merged image"]
  H["__NeoCB<br/>common headers"] --> T
  TR["NeoCBTr_…<br/>NeoCBIfc_Eep"] --> DG["Diagnostic<br/>packages"]
  classDef own fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class FC,CK,H,TR,BB own
  class BC,ML,V,T,PB,DG oth
```
*Table, check and hex file belong to the build. Only the hand-over modules at the end work at run time.*

##### Folder tree
| Module folder | Role |
|---|---|
| `__NeoCB` | Common headers: format of a flash block, its sub-blocks and its type |
| `__NeoCBTr` | One header that collects the interfaces of the hand-over modules |
| `FlashConfig` | Table of the project's flash blocks: static access code and generator |
| `NEOCBGEN` | Finished hex file and layout of the boot block, version data of software blocks, check at build time |
| `NeoCBIfc_Eep` | Description of the exchanged data |
| `NeoCBTr_Eep` | Callbacks for this data |
| `NeoCBTr_Post` | Follow-up work of the application after a programming session |

The ending `Eep` is a historical name for non-volatile memory.

##### Files by role
- **Static C and headers.** Folders with two leading underscores hold headers and no C code.
- **A hex file** in `NEOCBGEN`: the finished boot block. It is an input, not a build result.
- **Two generator styles in one folder:** `FlashConfig` uses older template files (`.xpt`, started by a
  workflow file) for the table and a Java generator with a FreeMarker template for the boot block data.
- **A Perl module** in `NEOCBGEN` for the check.
- **Descriptions:** ARXML parameter definitions next to NeoParVar files (`…_neoparvar.xml`).
  Both formats appear because the package connects basic software with classic components.

##### Configuration and generated output
The project's folder is `NeoConf/NeoCB/FlashConfig`: the values of the blocks and a few hand-written
files that name the delivered blocks. The build actions are described in three `.neobam` manifests.

| Output in `_neoout` | Content |
|---|---|
| `flashConfig_Cfg.c`, `flashConfig_Cfg.h` | Table of the flash blocks |
| `flashconfig_neobootctrl_cfg.h` | Place of the boot block, taken from the export of `NeoBootCtrl` |
| An XML file | The same table for documentation |

The value of the check in `NEOCBGEN` is easy to see. The block table, the memory layout and the
boot control come from three packages. A comparison during the build finds a mismatch before anybody
flashes an ECU.

##### Interfaces in and out
- **In:** the export of [NeoBootCtrl](01_NeoBootCtrl.md), the layout from `neo_MemLay` in
  [NeoBswLib](02_NeoBswLib.md).
- **Out:** the boot block for the post-build merge, and headers for diagnostic packages. For example, components of `NeoDiaApl` include the common
  header of `NeoCB`.

The content of the data blocks and the rules for programming are left out here on purpose.

##### Scheduling
`NeoCBTr_Post` has an init process and one cyclic process in the schedule of the project. All other
parts work at build time or when they are called.

##### AUTOSAR mapping
AUTOSAR has no module for a bootloader. The border is described in the Dcm: the application
receives the diagnostic request, prepares the change and jumps to the bootloader
(SWS_DiagnosticCommunicationManager 7.5.4.1).

| AUTOSAR | In the package |
|---|---|
| Jump between application and bootloader (Dcm) | Neighbour: the Dcm is in `NeoComDia` |
| Exchanged data | Described in `NeoCBIfc_Eep` |
| Description of flash blocks | Own format |

##### Related topics
- [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md): the chain of images
- [Post-build](../../../07_Post-Build/README.md): how image parts are merged
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): services and sessions

#### 4. Elsewhere
In an [MCUboot](https://docs.mcuboot.com/design.html) project the common facts are a flash map (areas
with id, device, offset and size) and a small trailer at the end of an image slot. The boot program and
the application must use the same layout.

### Summary Section
<!-- Written by me, from memory, after practising. -->
