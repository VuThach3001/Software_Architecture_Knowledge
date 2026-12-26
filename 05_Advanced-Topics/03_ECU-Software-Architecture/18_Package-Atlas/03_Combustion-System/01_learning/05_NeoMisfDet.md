---
id: atlas-combustion-system-n-05-neomisfdet
title: "NeoMisfDet — misfire detection for on-board diagnosis"
kind: package
packages: [NeoMisfDet, NeoEpm, NeoDSMBas, NeoTWCor]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.9.1, 7.9.5.5" }
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.1" }
  code:
    - { package: NeoMisfDet, path: "NeoMisfDet/__NeoMisfDet" }
    - { package: NeoMisfDet, path: "NeoMisfDet/__NeoMisfDetD" }
    - { package: NeoMisfDet, path: "NeoMisfDet/NeoMisfDet_Lib" }
    - { package: NeoMisfDet, path: "NeoMisfDet/NeoMisfDet_Misfire" }
    - { package: NeoMisfDet, path: "NeoMisfDet/NeoMisfDet_StcIfDSM" }
    - { package: NeoMisfDet, path: "NeoMisfDet/NeoMisfDet_Srv06" }
status: reviewed
---

# Cornell Notes

## Topic: NeoMisfDet — misfire detection for on-board diagnosis

### Cue Column
- Why does the law ask for a misfire detection?
- Which component connects the results with the fault management?
- What does the basic software leave to a misfire function?
- Which folder do I open for the test results that a tester reads?

### Notes Section

#### 1. Essence
A **misfire** is a combustion that does not happen or is too weak. Unburnt fuel then goes into the exhaust. It raises
the emissions and can damage the exhaust treatment. For this reason laws on on-board diagnosis (OBD) ask for a
detection. A missing combustion is visible on the crankshaft, because the shaft gets less push.
General topics: [Combustion](../../../12_Application-Software/04_Combustion/README.md) and [Fault
management](../../../11_Basic-Software/09_Fault-Management/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoMisfDet` detects misfires from the speed of the crankshaft and reports them to the on-board diagnosis.

This page is only a map of the building blocks. It does not describe the method, its data, or the situations in which
the function works. For a product, these details belong to the approval documents.

##### Position
Cluster *Combustion System*. The package starts at the engine position and ends at the fault management.

```mermaid
flowchart LR
    EPM["NeoEpm:<br/>engine position"] --> SIG["Signal part"]
    SIG --> EVL["Evaluation part"]
    EVL --> RES["Result part:<br/>collect and summarise"]
    RES --> IFD["Interface to the<br/>fault management"]
    IFD --> DSM["NeoDSMBas:<br/>fault memory"]
    RES --> TST["Test results for<br/>the OBD tester"]
    TST --> DSM
    RES --> OTH["Status for<br/>other functions"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    class EPM,SIG,EVL,RES,IFD,TST,OTH app
    class DSM svc
```
*A chain of small components, from the signal of the crankshaft to the report.*

##### Folder tree
| Folder or group | Role |
|---|---|
| Signal folders | Prepare the signal from the crankshaft |
| Evaluation folders | Judge the signal |
| `NeoMisfDet_Misfire` | Evaluates misfires for diesel engines and reports the result |
| Result folders | Collect and summarise the results |
| `NeoMisfDet_StcIfDSM` | Main interface between the results and the fault management |
| `NeoMisfDet_Srv06` | Provides the test results for the OBD service with the number 06 |
| `NeoMisfDet_Lib` | Functions that several components of the package share |
| Folder for global definitions | Shared constants |
| `__NeoMisfDet`, `__NeoMisfDetD` | Common headers and shared data |

The package has many small components. Do not read them in alphabetical order. Start with the interface to the fault
management and go backwards along the chain.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). For a diagnosis function
some of them are especially important:

- Configuration files (`*_confdata.xml`) name the faults of the package. The fault management collects them from all
  packages.
- `*_neospecdata.xml` and `*_neospecdoc.xml` describe the values for a tester.

##### Configuration and generated output
The package has no folder in `NeoConf`, and no C code is generated for it. Its faults appear in the generated
configuration of the fault management, together with the faults of all other packages. System constants select parts
when the software is built.

A change of the calibration data is not a small change here. The function is part of the approval of a vehicle.

##### Interfaces in and out
- **In**: engine position and speed from `NeoEpm`, the state of the engine from `NeoCoEng`, the state of the
  drivetrain from `NeoPwrTrn`, temperatures from `NeoTDev`.
- **Out**: faults and test results, for the fault management in `NeoDSMBas`.
- **Out**: status values, for example for `NeoCoEng` and `NeoInjCor`.

##### Scheduling
The chain begins **engine-synchronous**, because each result belongs to one combustion. The later parts, such as
summaries and reports, can be periodic and slower. This is a general rule: only the part that needs the crank angle
should follow it.

##### AUTOSAR mapping
The AUTOSAR Dem stores faults and supports OBD, but it leaves some tasks open. How a fault is detected, and how
misfires of single or several cylinders are filtered, is the task of the application (SWS_DiagnosticEventManager
7.9.1). For test results, the Dem has a central support for Service $06 (7.9.5.5). The engine position is described in
EXP_AIPowertrain 5.3.1.

##### Related topics
- [NeoTWCor](06_NeoTWCor.md): the correction of the crankshaft wheel
- [Fault management](../../../11_Basic-Software/09_Fault-Management/README.md): from a detected fault to the fault
  memory
- [System diagnosis](../../../12_Application-Software/08_System-Diagnosis/README.md): on-board diagnosis in general
- [Combustion](../../../12_Application-Software/04_Combustion/README.md): what a good combustion looks like

#### 4. Elsewhere
Petrol engines can also measure the ion current at the spark plug. With cylinder pressure sensors a missing combustion
is directly visible.

### Summary Section
<!-- Written by me, from memory, after practising. -->
