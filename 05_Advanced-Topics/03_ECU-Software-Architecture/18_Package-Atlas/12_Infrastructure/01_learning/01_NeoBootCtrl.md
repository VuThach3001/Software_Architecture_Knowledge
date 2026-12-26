---
id: atlas-infrastructure-n-01-neobootctrl
title: "NeoBootCtrl — builds the first software stage of the ECU"
kind: package
packages: [NeoBootCtrl, NeoConf, NeoBswLib, NeoCB, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.11.1" }
  code:
    - { package: NeoBootCtrl, path: "NeoBootCtrl/neo_NeoBootCtrl" }
    - { package: NeoConf, path: "NeoConf/NeoBootCtrl/neo_NeoBootCtrl" }
    - { package: configuration_output, path: "_neoout/neo_NeoBootCtrl_Report.txt" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset" }
status: reviewed
---

# Cornell Notes

## Topic: NeoBootCtrl — builds the first software stage of the ECU

### Cue Column
- Why does this package contain no C source?
- Which folder holds the boot code, and which one holds the project's values?
- Which generated file should a reader open first?
- Which two packages read an export of this package?
- What does AUTOSAR say about the stage before the EcuM?

### Notes Section

#### 1. Essence
After a reset, a small program runs before the application. It sets up the hardware and
hands over to the next software block. This program is the **boot stage**. AUTOSAR Classic
does not specify it. The general side is in
[Bootloader and DFU](../../../../../02_Software/03_Microcontrollers/10_Bootloader-DFU/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoBootCtrl` builds this first software stage. The boot code itself is delivered as
ready-made binary templates, one set per supported device. The package adds the project's
settings and writes the result as hex files. It is therefore a **generator package**: its
source language is Java, and no part of it is compiled into the application.

##### Position
Cluster *Infrastructure*. The atlas files it under services, but it does not sit in the
layers of the running application. It runs before them.

```mermaid
flowchart LR
  V["NeoConf/NeoBootCtrl<br/>project values"] --> G["NeoBootCtrl<br/>generator"]
  D["Device data and<br/>binary templates"] --> G
  G --> H["Hex parts of<br/>the boot stage"]
  G --> R["Report"]
  G -->|"reset lists"| RR["neo_Reset<br/>in NeoBswLib"]
  G -->|"boot block data"| CB["NeoCB"]
  H --> M["Post-build:<br/>merged image"]
  classDef boot fill:#fff3b0,color:#3d3510
  classDef svc fill:#e6d9ff,color:#302448
  classDef out fill:#e0e0e0,color:#222222
  class V,G,D boot
  class RR,CB svc
  class H,R,M out
```
*Everything on the left is input, everything on the right is generated. Two other packages use exports instead of a second hand-written list.*

##### Folder tree
| Folder | Role |
|---|---|
| `neo_NeoBootCtrl` | The only module: descriptions and generator |
| `__NeoBootCtrl` | Package data (name and version) only |

Inside the generator folder of `neo_NeoBootCtrl`:

| Subfolder | Content |
|---|---|
| `config`, `data` | Java classes that read and hold the project's values |
| `devices`, `lld` | Device descriptions as JSON: memory, reset sources, trap lists |
| `hxt` | Binary templates of the code parts: one per part and device, and for one part also per system basis chip |
| `hexgen` | Java classes that compute the configuration hex and link the parts |
| `templates` | FreeMarker templates for headers, the report and a copy script |
| `info` | Version information |

##### Files by role
- **Generator:** Java classes, found by the build through a `.javapath` file and started by
  a `_NEOBAM.arxml` manifest. The manifest declares two actions: *forward*, which prepares
  values for later steps, and *generate*.
- **Boot code:** `*.hxt` templates. They are inputs, not build results.
- **Descriptions:** a parameter definition (`…_EcucParamDef_confrules.arxml`), a BSW module
  description and a metadata file.

##### Configuration and generated output
The project's values are in one file of `NeoConf/NeoBootCtrl/neo_NeoBootCtrl`. The output
goes to `_neoout`:

| Output | Depends on | Reader |
|---|---|---|
| Hex files of the code parts | The device and the system basis chip; the project selects optional parts | Post-build merge |
| `neo_NeoBootCtrl_Cfg.hex` | The project's values | Boot code at run time |
| Reset and trap lists (JSON) | The device and the system basis chip | `neo_Reset` generator |
| Boot block data (JSON) | The project's values and the device | `NeoCB` generator |
| `neo_NeoBootCtrl_Report.txt` | Both | You |

The split between code and configuration has a practical effect. The code of a part is never
compiled in the project: it comes from a template. So a difference between two projects on the
same hardware comes from the values and from the selection of parts, and both start in the
project's values file.

> [!TIP]
> Do not start with a hex file. The report prints the same settings as readable tables, and
> two reports can be compared line by line.

##### Interfaces in and out
- **In:** project values, device data, and at run time the control from the start-up
  firmware of the chip.
- **Out at build time:** hex parts for the image, reset lists for `neo_Reset`, and data
  about the boot block for [NeoCB](04_NeoCB.md).
- **Out at run time:** the hand-over to the next block. There is no function call from the
  application into this package. Both sides only share agreed data, such as the common
  reset numbering.

How the boot stage decides, and what it checks, is left out here on purpose.

##### Scheduling
None. The boot stage runs once per start, before any operating system. The first function of
the application is the per-core entry in [NeoBswLib](02_NeoBswLib.md).

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Boot stage | Not standardised; own solution |
| Boot target of the EcuM (SWS_ECUStateManager 7.11.1) | Neighbour topic: the EcuM only offers functions to select and read a target |
| ECU configuration (parameter definition and values) | Used in the standard way, for a module that is not standard |

So the package borrows the AUTOSAR **method** for something outside the AUTOSAR
**architecture**.

##### Related topics
- [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md): the boot chain step by step
- [Post-build](../../../07_Post-Build/README.md): how hex parts become one image
- [Description formats](../../../04_Description-Formats/README.md): templates and metadata files

#### 4. Elsewhere
[MCUboot](https://docs.mcuboot.com/PORTING.html) is an open-source boot stage for
microcontrollers. It is delivered as source code. Its settings are preprocessor options in a
configuration header, so a changed setting means a rebuilt boot program. `NeoBootCtrl` goes the
other way: it joins ready-made code parts with generated settings.

### Summary Section
<!-- Written by me, from memory, after practising. -->
