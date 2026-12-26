---
id: atlas-powertrain-and-vehicle-n-07-neovehc
title: "NeoVehC — data that belongs to the whole vehicle"
kind: package
packages: [NeoVehC, NeoVehM, NeoVehDev, NeoDSMBas]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.4.4, 6.3.4" }
  code:
    - { package: NeoVehC, path: "NeoVehC/NeoGlbDa_LSum" }
    - { package: NeoVehC, path: "NeoVehC/NeoEngDa_LRunIn" }
    - { package: NeoVehC, path: "NeoVehC/NeoGlbDa_ActrActvn" }
    - { package: NeoVehC, path: "NeoVehC/__NeoGlbDa" }
status: reviewed
---

# Cornell Notes

## Topic: NeoVehC — data that belongs to the whole vehicle

### Cue Column
- Why does the name of this package mislead?
- Which kinds of data does it provide?
- Where are the special modes of the vehicle coordinated?
- Why should a function not calculate the total distance by itself?

### Notes Section

#### 1. Essence
Some information belongs to no single domain. The distance travelled is no engine value, but many functions need it.
Such data lives at the **vehicle level**. AUTOSAR leaves the coordination at this level out of its powertrain
interfaces (EXP_AIPowertrain 6.3.4). For interfaces without a clear home it has a collecting composition (5.4.4).
General topic: [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoVehC` provides **data for the whole vehicle**: the total distance, information about the run-in of the engine, a
common activation state for actuators, and values for displays and diagnostic services.

The letters suggest a *vehicle coordinator*. In practice the package provides, and it hardly coordinates. The special
modes of the vehicle are in `NeoVehM`.

This page names the role of the folders. It leaves out how a distance or a counter is formed.

##### Position
Cluster *Powertrain and Vehicle*. Few packages deliver to it, and a great many read from it.

```mermaid
flowchart LR
    IN["General signals:<br/>NeoVehDev, NeoCoEng"] --> GLB["Global data:<br/>NeoGlbDa folders"]
    IN --> RUN["NeoEngDa_LRunIn:<br/>run-in information"]
    FLT["NeoDSMBas:<br/>fault management"] --> DSP["Display control:<br/>lamp request"]
    IN --> SVC["Values for<br/>diagnostic services"]
    GLB --> USE["Packages of<br/>many clusters"]
    RUN --> ENG["NeoEngM, NeoOil"]
    DSP --> DRV["Display"]
    SVC --> TST["Tester"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class GLB,RUN,DSP,SVC,USE,ENG app
    class IN,FLT,DRV,TST ecu
```
*Four small parts without a common flow. They are together because they all belong to the vehicle and to no single
domain.*

##### Folder tree
| Folder or group | Role |
|---|---|
| `NeoGlbDa_LSum` | Provides the total distance |
| `NeoGlbDa_ActrActvn` | Provides a common activation state for actuators |
| `NeoEngDa_LRunIn` | Provides information about the run-in of the engine |
| Folder for the display control, `NeoDsplCtl_…` | Prepares the request for a lamp in the display |
| Folders for diagnostic services | Provide values that a standard service of on-board diagnosis can ask for |
| Folder for axis points | Common axes for maps |
| `__NeoGlbDa` and other `__` folders | Shared headers, descriptions and configuration items |

In the names, `NeoGlbDa` means global data, `NeoEngDa` engine data and `NeoDsplCtl` display control.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). The package is a good place to
compare two origins of code:

- `NeoGlbDa_LSum` is written by hand and has a public and an internal header.
- Most other folders were generated from function models.

From outside both look the same: a process, inputs, outputs and a description file. The folder with the axis points
has a description file and no code.

##### Configuration and generated output
The package has no folder in `NeoConf`. Calibration data and system constants adapt the parts to a project. The XML
files with configuration items name what other packages must know, for example a fault. The build collects these files
and builds the central tables of the basic software from them.

##### Interfaces in and out
- **In**: general signals of the vehicle and the engine, for example from `NeoVehDev` and `NeoCoEng`, and the state of
  a lamp from `NeoDSMBas`.
- **Out**: total distance, for functions in many clusters of the application.
- **Out**: run-in information, for `NeoEngM` and `NeoOil`.
- **Out**: values for displays and for diagnostic services.

The total distance shows the value of central data. One component writes it. Everybody else reads it and sees the same
number. If each function calculated its own distance, the numbers would drift apart.

##### Scheduling
All parts run in cyclic tasks of medium or low speed, because vehicle data changes slowly compared with an engine.
Nothing is bound to the crank angle.

##### AUTOSAR mapping
AUTOSAR has a similar collecting place, the miscellaneous part of vehicle motion (EXP_AIPowertrain 5.4.4). It closes
interfaces for which no better component is known yet. Such places are practical, but their names say little. The
components here have the older form with processes and messages.

##### Related topics
- [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md): what belongs to the
  vehicle level
- [NeoVehM](08_NeoVehM.md): special modes of the vehicle
- [Fault management](../../../11_Basic-Software/09_Fault-Management/README.md): the source of a lamp request
- [NeoFieDataMngt](03_NeoFieDataMngt.md): one of the many readers of vehicle data

#### 4. Elsewhere
In newer vehicles a central computer often owns such data and sends it to all control units. The rule stays the same:
one owner, many readers.

### Summary Section
<!-- Written by me, from memory, after practising. -->
