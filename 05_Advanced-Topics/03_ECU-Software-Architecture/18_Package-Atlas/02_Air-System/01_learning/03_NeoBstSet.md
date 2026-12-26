---
id: atlas-air-system-n-03-neobstset
title: "NeoBstSet — the set point of the boost pressure"
kind: package
packages: [NeoBstSet, NeoBstCtl]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.2" }
  code:
    - { package: NeoBstSet, path: "NeoBstSet/__NeoBstSet" }
    - { package: NeoBstSet, path: "NeoBstSet/NeoBstSet_AxisPoints" }
status: reviewed
---

# Cornell Notes

## Topic: NeoBstSet — the set point of the boost pressure

### Cue Column
- Which question does a set point answer?
- Which file shows the blocks of the set point, and which one their schedule?
- Which change needs a new build and which one does not?
- Where does the set point end and the control begin?

### Notes Section

#### 1. Essence
A controller needs a goal. For the boost pressure this goal is the **set point**: the pressure that fits the wanted
torque at the current engine speed. It must also stay inside the limits of the turbocharger, for example when the
surrounding air is thin.
General topic: [Air system](../../../12_Application-Software/02_Air-System/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoBstSet` is the place for the **set point of the boost pressure**. It describes the building blocks of the
calculation, their schedule and the sizes of their maps. The package can also serve a device that cools the charge
air. A project chooses if it has such a device.

The page explains where these descriptions are. How a product forms its set point is not part of it.

##### Position
Cluster *Air System*. The set point is the first step of the boost control. `NeoBstCtl` continues with the closed
loop.

```mermaid
flowchart LR
    DEM["Torque and<br/>speed of the engine"] --> SET["Set-point blocks"]
    HDR["neobstset.h:<br/>which blocks"] -.-> SET
    AXI["Axis-point file:<br/>which map sizes"] -.-> SET
    SCH["neobstset_neoparvar.xml:<br/>which task"] -.-> SET
    CAL["Calibration data:<br/>map values"] -.-> SET
    SET -->|"wanted pressure"| CTL["NeoBstCtl:<br/>closed loop"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef cfg fill:#e0e0e0,color:#222222
    class DEM,SET,CTL app
    class HDR,AXI,SCH,CAL cfg
```
*Solid arrows carry a value while the engine runs. Dotted arrows show descriptions that shape the software before.*

##### Folder tree
| Folder | Role |
|---|---|
| `__NeoBstSet` | Common headers, the schedule file, and a list of places where a test tool may replace a value |
| `NeoBstSet_AxisPoints` | Constants for the number of support points of each curve and map |

##### Files by role
| Question | File |
|---|---|
| Which blocks belong to the set point? | `neobstset.h`, the include list |
| In which kind of task does a block run? | `neobstset_neoparvar.xml` |
| How large is a map? | `neobstset_axispoints_neoparvar.xml` |
| Where can a test tool replace a value? | The configuration file in `__NeoBstSet` |

The blocks named in the header are a coordinator of the pressure control and the calculation of the desired value.
More blocks can follow for optional devices.

##### Configuration and generated output
The package has no folder in `NeoConf`, and no C code is generated for it. System constants decide which blocks are
included. The algorithm of a block can be an own component or shared software. This is a choice of the project, and it
is made when the software is built.

Two kinds of map data live in different places. This is the most common mistake:

- The **number of points** is a constant for the compiler. A change needs a new build.
- The **values** are calibration data. An engineer can change them with a calibration tool.

##### Interfaces in and out
- **In**: a set point needs the demand of the engine, such as torque or fuel quantity, and the engine speed. In general
  these values come from other clusters.
- **Out**: the wanted boost pressure, for the closed loop in `NeoBstCtl` and for functions that compare it with the
  real pressure.

The border to `NeoBstCtl` is a border of folders. The coordinator of the pressure control stands in the schedule files
of both packages.

##### Scheduling
The schedule file gives each block a process for the initialisation and a periodic one. No block is bound to the crank
angle. The final order of all processes is in the project schedule in `NeoConf/NeoOsShell`, and not here.

##### AUTOSAR mapping
AUTOSAR has no component for a boost set point. The coordination of air, fuel and ignition for a wanted torque belongs
to the *Engine Torque Mode Management* (EXP_AIPowertrain 5.3.2). The set point of the boost pressure is a part of this
general task.

##### Related topics
- [NeoBstCtl](02_NeoBstCtl.md): the closed loop and the noise protection
- [NeoAirMod](01_NeoAirMod.md): the model of the air path
- [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md): where the torque demand
  comes from
- [Description formats](../../../04_Description-Formats/README.md): how to read a `*_neoparvar.xml` file

#### 4. Elsewhere
Other designs form a set point for the air mass and turn it into a pressure with a model of the air path. In both
cases the goal and the loop that reaches it are separate parts.

### Summary Section
<!-- Written by me, from memory, after practising. -->
