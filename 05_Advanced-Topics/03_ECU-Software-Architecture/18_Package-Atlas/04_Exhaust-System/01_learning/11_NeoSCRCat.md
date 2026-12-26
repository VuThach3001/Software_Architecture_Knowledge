---
id: atlas-exhaust-system-n-11-neoscrcat
title: "NeoSCRCat — interfaces and helpers for the SCR catalyst"
kind: package
packages: [NeoSCRCat, NeoEGSPrepn, NeoDnoxCtl, NeoSCRCtl, NeoComEOL]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3" }
  code:
    - { package: NeoSCRCat, path: "NeoSCRCat/__NeoSCRCat" }
    - { package: NeoSCRCat, path: "NeoSCRCat/NeoSCRCat_If" }
    - { package: NeoSCRCat, path: "NeoSCRCat/NeoSCRCat_Srv" }
    - { package: NeoSCRCat, path: "NeoSCRCat/NeoSCRCat_AdprToObj" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSCRCat — interfaces and helpers for the SCR catalyst

### Cue Column
- Which three packages have SCR in their subject, and what is the difference?
- What does the interface folder do with the NOx signals?
- What is an adapter to an object?
- Which helper functions does the package offer?

### Notes Section

#### 1. Essence
In an **SCR catalyst** ammonia reacts with nitrogen oxides (NOx) and forms nitrogen and water. SCR means *selective
catalytic reduction*. The **efficiency** tells which part of the NOx disappears. Software needs this number, and it
needs the NOx values around the catalyst.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSCRCat` holds the **interfaces and helper functions for an SCR catalyst**. It connects the functions of the
catalyst with the rest of the software. Do not mix it up with its neighbours:

| Package | Subject |
|---|---|
| `NeoSCRCat` | The catalyst: NOx signals, efficiency values, service values |
| `NeoDnoxCtl` | The dosing system: quantity, pressure, heating |
| `NeoSCRCtl` | Diagnostic data and support functions of the whole SCR system |

A project chooses its devices, and also the source of the catalyst model. This page describes neither a model nor how
the catalyst is judged.

##### Position
Cluster *Exhaust System*. The package stands between the prepared sensor signals and the functions of the catalyst.

```mermaid
flowchart LR
    EGS["NeoEGSPrepn:<br/>NOx by place"] --> IF["NeoSCRCat_If:<br/>interface"]
    IF --> CHK["Diagnosis part"]
    MDL["Model of the catalyst,<br/>chosen by the project"] --> ADP["NeoSCRCat_AdprToObj:<br/>adapter"]
    ADP -->|"efficiency"| EGS
    TST["Diagnostic<br/>tester"] <-->|"service values"| ADP
    SRV["NeoSCRCat_Srv:<br/>helper functions"] -->|"offered to"| USE["Functions of<br/>the SCR system"]
    CHK --> OUT["Status for<br/>other functions"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cdd fill:#fff3b0,color:#4a3f10
    classDef neu fill:#e0e0e0,color:#222222
    class EGS,IF,CHK,MDL,ADP,SRV,OUT,USE app
    class TST neu
```
*The interface brings signals in, and the adapter brings results of a model out. The helper functions are offered to
functions of the SCR system.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoSCRCat_If` | Takes the NOx values and their flags from the signal preparation, and offers them under names of this package |
| `NeoSCRCat_AdprToObj` | Adapter between the catalyst functions of a project and the rest of the software |
| `NeoSCRCat_Srv` | Helper functions, for example a time delay, an integrator with limits, and mathematical functions |
| Diagnosis part | Checks around the NOx signals |
| `__NeoSCRCat` | Common header and shared data |

The word *object* in the name of the adapter means a part of the software that a project adds. The adapter translates
its names into the names of the package.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). `NeoSCRCat_Srv` is written
by hand. The other components are generated from function models. The adapter has one more kind of file,
`*_eep_confdata.xml`. It describes values in the non-volatile memory.

##### Configuration and generated output
The package has no folder in `NeoConf`, and the build generates only the usual data headers for it.

| I want to change ... | Place |
|---|---|
| Which model stands behind the adapter | System constants and the project software, then a new build |
| Which sensor delivers a NOx value | Not here. It is the job of `NeoEGSPrepn` |
| A stored value | Its description is in the `*_eep_confdata.xml` file of the adapter |

##### Interfaces in and out
- **In**: NOx values by place, with their flags, from `NeoEGSPrepn`.
- **In**: results of the catalyst model.
- **Out**: efficiency values for `NeoEGSPrepn`.
- **In and out**: service values. A tester reads and writes them, and `NeoComEOL` coordinates such services.

So `NeoEGSPrepn` is on both sides. It delivers the signals, and it reads the efficiency.

##### Scheduling
The interface and the adapter run in a task of medium speed, because their readers need a fresh value. The diagnosis
part runs in a slow task. The helper functions have no task. They run in the task of their caller.

##### AUTOSAR mapping
AUTOSAR counts such functions to the composition *Combustion Engine* (EXP_AIPowertrain 5.3) and does not describe a
catalyst. The adapter has a general counterpart: when two components have different interfaces, AUTOSAR also puts a
mapping or an adapter component between them.

##### Related topics
- [NeoDnoxCtl](01_NeoDnoxCtl.md): the dosing system
- [NeoSCRCtl](12_NeoSCRCtl.md): diagnostic data of the SCR system
- [NeoEGSPrepn](03_NeoEGSPrepn.md): the NOx values
- [Software components](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md): interfaces
  between components

#### 4. Elsewhere
SCR catalysts are also used in power plants and on ships.

### Summary Section
<!-- Written by me, from memory, after practising. -->
