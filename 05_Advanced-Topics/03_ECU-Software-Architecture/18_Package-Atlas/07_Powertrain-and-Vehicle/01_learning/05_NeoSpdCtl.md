---
id: atlas-powertrain-and-vehicle-n-05-neospdctl
title: "NeoSpdCtl — desired engine speeds and a part of the governor"
kind: package
packages: [NeoSpdCtl, NeoTCE, NeoEpm, NeoCoEng]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.1, 5.3.2" }
  code:
    - { package: NeoSpdCtl, path: "NeoSpdCtl/NeoSpdCtl_Adpr" }
    - { package: NeoSpdCtl, path: "NeoSpdCtl/NeoHLSDem_NMaxPTCoord" }
    - { package: NeoSpdCtl, path: "NeoSpdCtl/NeoLIGov_PGovr" }
    - { package: NeoSpdCtl, path: "NeoSpdCtl/__NeoSpdCtl" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSpdCtl — desired engine speeds and a part of the governor

### Cue Column
- Which speed does the name mean: the engine or the vehicle?
- Which folder provides the desired idle speed?
- Where does the result of the governor go?
- Why are the set value and the governor separate components?

### Notes Section

#### 1. Essence
An engine without a load would stop or run too fast if nobody controlled its speed. A **governor** compares a desired
speed with the actual speed and asks for more or less torque. At idle the desired speed is low. AUTOSAR places the
control of the engine speed in the torque and mode management of the engine (EXP_AIPowertrain 5.3.2).
General topic: [PID controller](../../../../../02_Software/14_Control-Theory/01_PID-Controller/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSpdCtl` is about the **speed of the engine**, not about the speed of the vehicle. It provides desired engine
speeds under fixed names, and it holds the proportional part of the idle governor.

You find no cruise control here. This page shows the structure only. It leaves out conditions, limits and monitoring.

##### Position
Cluster *Powertrain and Vehicle*, between the sources of a speed wish and the torque coordination of the engine.

```mermaid
flowchart LR
    SRC["Speed wishes,<br/>for example from<br/>NeoComVeh"] --> LOW["NeoSpdCtl_Adpr:<br/>desired idle speed"]
    SRC --> GOV["NeoLIGov_PGovr:<br/>proportional part"]
    EPM["NeoEpm:<br/>engine speed"] --> GOV
    DEM["NeoEngDem:<br/>engine demands"] --> UPP["NeoHLSDem_NMaxPTCoord:<br/>upper desired speed"]
    GOV -->|"torque"| TQC["NeoTCE:<br/>torque coordination"]
    LOW --> USE["Many readers"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class SRC,LOW,GOV,DEM,UPP,TQC,USE app
    class EPM ecu
```
*Desired speeds and the governor are separate. The governor only asks for torque, and another package decides.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoSpdCtl_Adpr` | Adapter: provides the desired idle speed and its distance to the actual speed |
| `NeoHLSDem_NMaxPTCoord` | Provides the upper desired engine speed |
| `NeoLIGov_PGovr` | Proportional part of the governor. Its output is a torque |
| Folder for on-board diagnosis | Contribution of the speed control to the diagnosis |
| `__NeoSpdCtl` | Shared header, description and configuration items of the package |

Three abbreviations help to read the names. `LIGov` is the governor for low idle, `HLSDem` is the demand for the high
and the low speed, and `Adpr` is an adapter.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). Most components were generated from
function models. The folder for on-board diagnosis is written by hand, so it has separate public and internal headers.

An **adapter** is small on purpose. It takes a value from one interface and provides it under the name and in the unit
that the application expects. The C file is short, but its output is one of the most used values of the cluster.

##### Configuration and generated output
The package has no folder in `NeoConf`. System constants select the variant of the speed control, and calibration data
holds the parameters. Both are decisions of a project. The XML files with configuration items next to the C files name
the faults that a component reports.

For debugging, the message headers in `_neogen` are useful. They show under which name a desired speed is published.

##### Interfaces in and out
- **In**: speed wishes and parameters, for example from `NeoComVeh`. The actual engine speed comes from `NeoEpm`.
- **In**: the highest engine speed that the engine accepts, from `NeoEngDem`. In some variants `NeoEngDem` also reads the
  resulting upper speed.
- **Out**: desired idle speed, for `NeoCoEng`, `NeoEngStrt`, `NeoEngM`, `NeoFlSply`, `NeoPwrTrn` and others.
- **Out**: torque of the governor, for `NeoTCE`.

Why do so many packages read the idle speed? Most of them do not control the speed. They use the value as a
**reference**: it tells them where idle is.

##### Scheduling
The desired speeds are updated in a fast cyclic task, because many functions depend on them. A governor needs a fresh
engine speed, so it belongs to the fastest parts of the application. The schedule file of `NeoConf/NeoOsShell` shows
the place of each process.

##### AUTOSAR mapping
In the AUTOSAR interfaces the powertrain coordinator collects the speed wishes from all sources, for example from the
transmission (EXP_AIPowertrain 5.1). The control of the engine speed belongs to the torque and mode management
(5.3.2). The package has parts of both. Its components have the older form with processes and messages.

##### Related topics
- [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md): engine speed control
  compared with vehicle speed control
- [PID controller](../../../../../02_Software/14_Control-Theory/01_PID-Controller/README.md): what a proportional part
  does
- [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md): where the torque of the
  governor goes
- [NeoPwrTrn](04_NeoPwrTrn.md): the desired speed from the view of the powertrain

#### 4. Elsewhere
A stationary engine with a generator has the same task in a simpler form. It must hold one speed for its whole life,
whatever the load is.

### Summary Section
<!-- Written by me, from memory, after practising. -->
