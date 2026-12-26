---
id: atlas-engine-and-torque-n-06-neosysco
title: "NeoSysCo — the observer for on-board diagnosis"
kind: package
packages: [NeoSysCo, NeoDiaApl, NeoDSMApl, NeoCoEng, NeoConf]
sources:
  code:
    - { package: NeoSysCo, path: "NeoSysCo/__NeoSysCo" }
    - { package: NeoSysCo, path: "NeoSysCo/NeoSysDiag_ObdObsvr" }
    - { package: NeoSysCo, path: "NeoSysCo/NeoSysOba_TstrIf" }
    - { package: NeoConf, path: "NeoConf/NeoSysCo" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSysCo — the observer for on-board diagnosis

### Cue Column
- What does an observer do that a monitor does not do?
- What do the two folder prefixes stand for?
- Who reads the results?
- Why is the package name misleading?

### Notes Section

#### 1. Essence
On-board diagnosis consists of many **monitors**. Each one checks one part of the vehicle and gives a result. A tester
wants more than a single result. It wants an overview that is collected, stored and presented in a fixed form. An
**observer** has this job. It does not check the vehicle itself, it follows the monitors.
General topic: [System diagnosis](../../../12_Application-Software/08_System-Diagnosis/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSysCo` is such an observer for on-board diagnosis. It collects results of monitors, keeps and evaluates them, and
prepares them for the tester.

The name can be read as "system coordinator", but the package coordinates no engine or vehicle states. That job belongs
to `NeoCoEng` for the engine and to `NeoPwrTrn` for the powertrain.

This page shows building blocks and data flow only. How results are evaluated is not described.

##### Position
Cluster *Engine and Torque*, application layer. In its content it belongs to diagnosis.

```mermaid
flowchart LR
    MON["Monitors in<br/>other packages"] --> OBS["NeoSysDiag_...<br/>observe and collect"]
    OBS --> EVA["NeoSysOba_...<br/>evaluate"]
    CFG["List in<br/>NeoConf/NeoSysCo"] -.-> EVA
    EVA <--> MEM["Non-volatile<br/>memory"]
    OBS --> TST["Diagnostic<br/>communication"]
    EVA --> TST
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef services fill:#e6d9ff,color:#302448
    class MON,OBS,EVA,CFG app
    class MEM services
    class TST ecu
```
*The package stands between the monitors and the tester. The dotted line is configuration at build time.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoSysDiag_ObdObsvr` | The observer |
| Further `NeoSysDiag_ObdObsvr...` folders | Adapter for stored test results, shared data and statistics |
| `NeoSysDiag_MCSP` | Prepares a further value for the tester |
| `NeoSysOba_...`: adapter and configuration | Take over results of the observer group |
| `NeoSysOba_...`: calculation and statistics | Evaluate the results |
| `NeoSysOba_Mem` | Storage |
| `NeoSysOba_TstrIf` | Interface to the tester |
| `__NeoSysCo`, `__NeoSysDiag` | Shared headers and data |

The two groups form a chain: monitor, observer group, evaluation group, tester. If you look for a wrong value on the
tester, walk this chain backwards, starting at the interface.

##### Files by role
The roles are those of the [common pattern](../README.md#the-common-pattern). The descriptions of
variables are especially important here, because values that a tester reads need a name, a unit and a conversion.

##### Configuration and generated output
`NeoConf/NeoSysCo` holds the list for the evaluation. It has the form of the generator in `NeoCoEng_NeoConf`, so the output
comes from the generator that [NeoCoEng](01_NeoCoEng.md) provides. The assignment of values to tester services belongs to
the configuration of the diagnostic packages, not to this one.

##### Interfaces in and out
- **In**: results from packages that contain monitors, test results from the fault management, and general vehicle values
  such as the travelled distance.
- **Out**: prepared values to the diagnostic packages, for example `NeoDiaApl` and `NeoDSMApl`, and from there to the tester.

##### Scheduling
All parts are time-based.

##### AUTOSAR mapping
In AUTOSAR the fault memory is a module of the basic software, the *Diagnostic Event Manager*, and the services for the
tester belong to the *Diagnostic Communication Manager*. An observer as in this package is application software above
them. The package is an application component of the older kind, with messages and processes.

##### Related topics
- [Fault management](../../../11_Basic-Software/09_Fault-Management/README.md): where test results are stored
- [NeoCoEng](01_NeoCoEng.md): coordination of the engine, and the generator
- [System diagnosis](../../../12_Application-Software/08_System-Diagnosis/README.md): monitors, readiness and tester services

#### 4. Elsewhere
Legal texts for on-board diagnosis define what a generic tester must be able to read. How a controller collects the data
inside is the choice of its supplier.

### Summary Section
<!-- Written by me, from memory, after practising. -->
