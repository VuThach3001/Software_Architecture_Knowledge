---
id: atlas-system-services-n-02-neodiaapl
title: "NeoDiaApl — what a tester reads and starts in this product"
kind: package
packages: [NeoDiaApl, NeoComDia, NeoComEOL, NeoDiaBas, NeoDSMBas, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.2.6, 7.5.2.15, 7.8" }
  code:
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_RC" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoBasSvrAppl_Sig" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoBasSvrAppl_RdSg" }
    - { package: NeoConf, path: "NeoConf/NeoComDia/neobassvrappl_signals_confdata.xml" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_DspUds.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDiaApl — what a tester reads and starts in this product

### Cue Column
- Who calls the functions of this package?
- Which folder holds data identifiers, and which holds routines?
- Why are small ARXML files stored next to the C files?
- What is the difference between `NeoDiaApl`, `NeoDiaBas` and `NeoDiaSrv`?

### Notes Section

#### 1. Essence
Dcm knows the diagnostic protocol but not the product. For each **data identifier** (DID) it needs a function that delivers
the bytes (SWS Dcm 7.5.2.6 and 7.8). For each **routine** it needs functions to start it, stop it and read its result
(7.5.2.15). Someone has to write these functions for the product. General topic:
[UDS and OBD](../../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDiaApl` holds the product side of UDS diagnosis: the functions behind data identifiers and routines, and helper
functions for them. The protocol is in `NeoComDia`.

##### Position
Cluster *System Services*. The package is called from Dcm above it and collects values from many packages below it.

```mermaid
flowchart TB
  DCM["Dcm in NeoComDia<br/>protocol"] --> DID["NeoEcuDiagAppl_DID<br/>data identifiers"]
  DCM --> RC["NeoEcuDiagAppl_RC<br/>routines"]
  DID --> BAS["NeoBasSvrAppl_*<br/>older service functions"]
  RC --> BAS
  RC --> EOL["NeoComEOL<br/>test sequences"]
  EOL --> BAS
  BAS --> SIG["NeoDiaBas<br/>list of signals"]
  BAS --> DSM["NeoDSMBas<br/>fault memory"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  class DCM srv
  class DID,RC,BAS,EOL app
  class SIG,DSM cdd
```
*Dcm enters through two folders. The older functions below them are shared with the end-of-line tests.*

##### Folder tree
| Group | Role |
|---|---|
| `NeoEcuDiagAppl_DID` | Functions for data identifiers, one C file per group of data. One file collects values that belong to other control units |
| `NeoEcuDiagAppl_RC` | Functions for routines, one file per routine group |
| `NeoBasSvrAppl_Sig`, `NeoBasSvrAppl_RdSg` | Project list of signals, and reading a signal by its identifier |
| `NeoBasSvrAppl_*` for stored data | Adaptation values, coding of the control unit, identification data |
| `NeoBasSvrAppl_*` for faults | Access to the fault memory; mileage, date and time that belong to a fault |
| `NeoBasSvrAppl_*` for tests | Handshake between tester and process, conditions for a test, single component tests |
| `__NeoBasSvrAppl` and helper folders | Shared headers and small functions |

The names show the age of a function. `NeoEcuDiagAppl_*` was written for Dcm. `NeoBasSvrAppl_*` comes from an older service
layer and stays in use, because Dcm functions and end-of-line tests call it.

##### Files by role
- **C code**: read and write functions, routine functions, a few cyclic helper processes.
- **ECUC fragments** (`*_ecucvalues.arxml`): next to the C file. A fragment tells the Dcm generator which identifier exists and
  which function serves it.
- **Descriptions**: `*_neoparvar.xml` for variables, `*_confdata.xml` for entries in the signal list.

> [!NOTE]
> Code and its Dcm configuration are neighbours here. To add a data identifier, change both files in the same folder.

##### Configuration and generated output
`NeoConf` has no folder `NeoDiaApl`. Project values are in `NeoConf/NeoComDia`, for example the project part of the signal list,
`neobassvrappl_signals_confdata.xml`.

| Generated file | Content that comes from this package |
|---|---|
| `_neoout/Dcm_Lcfg_DspUds.c` | Table of data identifiers and routines with the function names |
| `_neoout/neosignals_report.txt` | List of signals, written by the generator of `NeoDiaBas` |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `Dcm` | Read, write, start, stop, get results |
| In | `NeoComEOL` | Helper functions for tests |
| Out | `NeoDiaBas` | Read a signal in its display format |
| Out | `NeoDSMBas`, `NeoDSMApl` | Fault data |
| Out | Memory stack | Stored identification and adaptation data, through the older EEPROM interface |
| Out | Application packages | Values of functions, start of a test |

##### Scheduling
Most functions run when Dcm calls them, so in the cyclic task of Dcm. This task can be on another core than the owner of the
data, so a function must read such data consistently. Initialisation is
in an init task. Helper processes run mainly in a slow cyclic task.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Data functions of a DID (Dcm 7.8) | `NeoEcuDiagAppl_DID` |
| Functions of `RoutineControl` (7.5.2.15) | `NeoEcuDiagAppl_RC` |
| Software component with diagnostic ports | The usual home of such functions in a pure AUTOSAR project |

##### Related topics
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): data identifiers, routines, sessions
- [End-to-End Flows](../../../13_End-to-End-Flows/README.md): a request from the bus to the response
- [Integration Recipes](../../../15_Integration-Recipes/README.md)
- [NeoDiaBas](03_NeoDiaBas.md) and [NeoDiaSrv](04_NeoDiaSrv.md): the two neighbours with similar names

#### 4. Elsewhere
In every UDS server the product must write its own data and routine functions; only the way to register them differs.

### Summary Section
<!-- Written by me, from memory, after practising. -->
