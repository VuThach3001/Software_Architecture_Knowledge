---
id: atlas-software-and-tool-configuration-n-05-neoconf
title: "NeoConf — where the values of the project are"
kind: package
packages: [NeoConf, NeoComVeh, NeoGConf, NeoTOOLCONF, NeoSysVar, configuration_output]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.2" }
    - { release: R19-11, document: TR_Methodology, section: "2.7.3" }
  code:
    - { package: NeoConf, path: "NeoConf" }
    - { package: NeoConf, path: "NeoConf/__CONFIG" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell" }
    - { package: NeoConf, path: "NeoConf/Mcal" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: configuration_output, path: "_neoout" }
status: reviewed
---

# Cornell Notes

## Topic: NeoConf — where the values of the project are

### Cue Column
- I know the module. Where is its value?
- The file of the module does not contain the parameter. Where do I look next?
- Which value did the build use in the end?
- Which three kinds of settings are *not* in `NeoConf`?

### Notes Section

#### 1. Essence
In AUTOSAR, basic software is delivered as code or templates, and a project supplies the **configuration values**. The values of one
ECU may lie in many files. The tools treat all of them as one description (TPS_ECUConfiguration 2.2). So the question
"where is this value?" can have more than one answer. General topic:
[ECU Configuration](../../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoConf` is the configuration tree of the project. A delivered package stays unchanged, and the choices of the project for it are here.

##### Position
Cluster *Software and Tool Configuration*. Its folders repeat the names of the packages that they configure.

```mermaid
flowchart LR
  P["NeoConf<br/>project values"] --> M["Merge by<br/>short name"]
  S["Values of the supplier<br/>in the package"] --> M
  N["Values from<br/>network data"] --> M
  F["Values beside<br/>a function"] --> M
  M --> W["Forwarders<br/>add values"]
  W --> O["Result in<br/>_neoout"]
  classDef cfg fill:#fff3b0,color:#3a3000
  classDef bus fill:#d9f2d9,color:#193c2c
  classDef app fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class P,S cfg
  class N bus
  class F app
  class M,W,O oth
```
*`NeoConf` is the largest source of values, but not the only one. The result on the right shows what the build really used.*

##### Folder tree
**Find the value of a module.** Go through these steps in order:

| Step | Look here | Typical content |
|---|---|---|
| 1 | `NeoConf/<Package>/<Module>/<Module>_EcucValues.arxml` | Choices of the project |
| 2 | `*_Prot_EcucValues.arxml` in the package of the module | Values that the supplier fixes |
| 3 | `NeoComVeh/NeoComScl_NetMtrx` | Values derived from the network description |
| 4 | The component or module that needs the service: its package, or its own folder in `NeoConf` | Its own NVRAM blocks and diagnostic events |
| 5 | `_neoout`: generated `<Module>_Cfg` files, reports, for some modules `<Module>_EcucValuesPro.arxml` | The result, with forwarded values |

For a quick answer, start with step 5 and go back to the source from there. Never edit step 5. What the forwarders added is also saved in
one file in `_neofwd`.

Three examples: for `Mcu`, step 1 is enough. For `NvM`, steps 1, 2 and 4 all add blocks or settings. `Com` has no folder in `NeoConf`, its
values come from step 3. Search without regard to upper and lower case, because the file names are not uniform.

**Find a subject:**

| Subject | Folder in `NeoConf` |
|---|---|
| ECU extract, top-level composition, RTE values, partitions | `__CONFIG` |
| Order of the processes in the tasks | `NeoOsShell` |
| Memory layout | `NeoBswLib/neo_MemLay` |
| Drivers | `Mcal`, one folder per driver |
| Memory stack | `Mem` |
| Base types and compiler | `NeoCel_NeoConf` |
| Code syntax and pragmas of generated data | `NeoOSPCust` |
| Small AUTOSAR adapters | `NeoConfAr` |
| Project header of older components | `Common` |

##### Files by role
- **ECU configuration values** (`*_EcucValues.arxml`): input of the configuration process.
- **Headers for a library or an older module** (`*_conf.h`, `*_Cfg_*.h`): compiled directly.
- **Configuration data of components** (`*_confdata.xml`): input of in-house generators.
- **Adapters** (C and header): they supply an interface that a component expects and no other part offers.
- **Java actions**: integration steps that the build runs, for example automatic connections and checks.

So `NeoConf` is not only data. It also holds code that belongs to this one project.

##### Configuration and generated output
| Setting | Not here, but in |
|---|---|
| Constant that selects a variant at build time | `NeoGConf` |
| Setting of a tool or of the build | `NeoTOOLCONF` |
| Software switch that acts at run time | Defined in `NeoSysVar`, with project data in `NeoConf` |
| Calibration value | Component description, data set, or a later calibration |

The output of the configuration process is in `_neoout`.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Out | Configuration process | All ECU configuration values |
| Out | RTE generation | Composition, connections, partitions |
| Out | OS generation | Schedule of the processes |
| Out | Compiler | Headers and adapters |

##### Scheduling
`NeoConf` defines the schedule of the whole ECU in `NeoOsShell`, but apart from a few adapters it has no processes of its own.

##### AUTOSAR mapping
| AUTOSAR term | In the package |
|---|---|
| ECU Configuration Values | `*_EcucValues.arxml` |
| ECU extract, flat map | `__CONFIG` |
| Activity *Prepare ECU Configuration* (TR_Methodology 2.7.3) | Creates and completes the value files of this tree |

##### Related topics
- [Configuration Process](../../../03_Configuration-Process/README.md): how values are merged, checked and forwarded
- [OS and Scheduling](../../../09_OS-and-Scheduling/README.md): the process schedule
- [Integration Recipes](../../../15_Integration-Recipes/README.md): which files a change touches
- [NeoGConf](06_NeoGConf.md) and [NeoTOOLCONF](09_NeoTOOLCONF.md): the two other kinds of settings

#### 4. Elsewhere
Projects with an open real-time kernel often keep all choices in one configuration header. The idea is the same: delivered code stays unchanged.

### Summary Section
<!-- Written by me, from memory, after practising. -->
