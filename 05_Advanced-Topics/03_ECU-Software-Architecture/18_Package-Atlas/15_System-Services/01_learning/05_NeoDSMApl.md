---
id: atlas-system-services-n-05-neodsmapl
title: "NeoDSMApl — the project side of fault management"
kind: package
packages: [NeoDSMApl, NeoDSMBas, NeoComDia, NeoSysCo, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.4, 7.7.7, 7.11.2" }
  code:
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDSM_NeoConf" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDSMEnv" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDemDcmIf" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDiagSt" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDTRObs" }
    - { package: NeoConf, path: "NeoConf/NeoDSMApl" }
    - { package: configuration_output, path: "_neoout/neodsm_report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDSMApl — the project side of fault management

### Cue Column
- What does the base ask the project for, and which folder answers?
- Dcm wants to read trouble codes. Which package gives the answer?
- What is the job of an observer folder?
- Where are the values of one component, and where are the values of the whole project?

### Notes Section

#### 1. Essence
A fault manager has a general part and a project part. The general part stores events. The project decides which data are saved
together with a fault (SWS Dem 7.7.7) and how a tester sees the trouble codes (7.4 and 7.11.2). General topic:
[Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDSMApl` adapts the fault manager `NeoDSMBas` to the project. It holds central settings, callback functions, the saved
environment data, the reading interface for Dcm, and observers.

##### Position
Cluster *System Services*, between the fault manager and its readers.

```mermaid
flowchart TB
  DCM["Dcm in NeoComDia"] -->|"select, filter, read"| IF["NeoDemDcmIf"]
  CO["NeoSysCo"] --> OB["NeoDTRObs"]
  subgraph APL["NeoDSMApl"]
    IF
    OB
    CF["NeoDSM_NeoConf<br/>settings, callbacks"]
    EN["NeoDSMEnv<br/>environment data"]
    ST["NeoDiagSt<br/>change of fault state"]
  end
  IF --> BAS["NeoDSMBas<br/>event memory"]
  OB --> BAS
  BAS -->|"asks for data"| CF
  BAS -->|"asks for data"| EN
  BAS --> ST
  ST --> COM["Bus message"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  class DCM,COM srv
  class IF,OB,CF,EN,ST,CO app
  class BAS cdd
```
*Readers enter from the top. The base itself also calls this package, when it needs data of the project.*

##### Folder tree
| Module folder | Role |
|---|---|
| `NeoDSM_NeoConf` | Central settings: classes of faults, general options, callbacks that give the base data of the vehicle |
| `NeoDSMEnv` | Collects the environment data that are saved with a fault |
| `NeoDemDcmIf` | The Dem functions that Dcm calls: select a trouble code, filter by status, read stored data |
| `NeoDFESCnt` | Summary information, calculated from the entries of the event memory |
| `NeoDiagSt` | Tells other control units by a bus message that a fault state has changed |
| `NeoDTRObs` | Reads stored test results for other packages |
| `NeoDFCObsvr`, `NeoDFESObsvr`, `NeoDSMAppl_Obsvr` | Observers: additional status data and views of the event memory, for example for a measurement tool |
| Further project folders | Small functions of the project around the base |
| `__NeoDSMApl` | Collector headers for users of the package |

##### Files by role
- **C code**: mostly one file per folder.
- **Settings**: `*_confdata.xml` next to the code, because every component of the platform describes its fault checks this way.
- **AUTOSAR part**: ECUC fragments for Dem and Det in `NeoDSM_NeoConf`, and a module description in `NeoDiagSt`.
- **Headers**: `neodsmapl.h` for the package. The older names `neodfc.h` and `neodfes_dia.h` in the same folder remain for users
  that expect them.

##### Configuration and generated output
There are three levels of values:

| Level | Where |
|---|---|
| One fault check of one component | `*_confdata.xml` in the folder of that component |
| Default of the package | `*_confdata.xml` in `NeoDSMApl` |
| Decision of the project | `NeoConf/NeoDSMApl`, for example `neodsm_confprj_confdata.xml` |

The generator is in `NeoDSMBas/__NeoDSMBas`. It reads all three levels and writes the tables and `neodsm_report.txt` to
`_neoout`. The observer for fault checks has a small generator of its own, which writes `neodfcobsvr_auto_conf.c`.

> [!TIP]
> If a value of a fault check is not what you expect, read `neodsm_report.txt` first. It shows the result after all levels
> are merged.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `Dcm` | Selection and reading of trouble codes |
| In | `NeoSysCo` | Reading of stored test results |
| In | `NeoDSMBas` | Callbacks for environment and vehicle data |
| Out | `NeoDSMBas` | Access to the event memory |
| Out | Communication | Message about a changed fault state |

##### Scheduling
Reading functions run in the context of Dcm, callbacks in the context of the base. The cyclic parts run mainly in
slower cyclic tasks.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Interface between Dem and its diagnostic clients (Dem 7.11.2) | `NeoDemDcmIf` |
| Event related data (7.7.7) | `NeoDSMEnv` supplies the project part |
| Reporting of events | not here: `NeoDSM2AUTOSAR` in `NeoDSMBas` |

So the Dem interface is divided: components report through `NeoDSMBas`, and Dcm reads through `NeoDSMApl`.

##### Related topics
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md): fault checks, event memory, Dem adapter
- [System Diagnosis](../../../12_Application-Software/08_System-Diagnosis/README.md): the observer that uses the test results
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): the reading side

#### 4. Elsewhere
With a Dem from an AUTOSAR supplier, most of this package would be configuration of Dem, plus callback functions in software
components.

### Summary Section
<!-- Written by me, from memory, after practising. -->
