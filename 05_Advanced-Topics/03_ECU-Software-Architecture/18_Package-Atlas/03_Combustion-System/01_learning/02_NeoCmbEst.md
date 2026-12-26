---
id: atlas-combustion-system-n-02-neocmbest
title: "NeoCmbEst — cylinder pressure and combustion centre from models"
kind: package
packages: [NeoCmbEst, NeoCmbCtl, NeoInjHyd, NeoEpm, NeoAirMod]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.1" }
  code:
    - { package: NeoCmbEst, path: "NeoCmbEst/__NeoCmbEst" }
    - { package: NeoCmbEst, path: "NeoCmbEst/NeoCmbPMdl_Adpr" }
    - { package: NeoCmbEst, path: "NeoCmbEst/NeoCmbPMdl_InjChartc" }
    - { package: NeoCmbEst, path: "NeoCmbEst/NeoCmbPMdl_PCalcn" }
    - { package: NeoCmbEst, path: "NeoCmbEst/NeoCmbPosn_CalcPosn" }
    - { package: NeoConf, path: "NeoConf/NeoCmbEst_NeoConf" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCmbEst — cylinder pressure and combustion centre from models

### Cue Column
- Which two estimates come from this package?
- What does a caller give to the pressure model, and what does it get?
- Which component hides the model from its callers?
- Which file must I not edit because a tool writes it?

### Notes Section

#### 1. Essence
Some values in a cylinder are useful but difficult to measure. A **model** estimates them from known values. For the
pressure these are the air in the cylinder, the volume at a crank angle and the injected fuel. For the centre of
combustion it is the crankshaft speed: each combustion speeds the shaft up for a short time.
General topic: [Combustion](../../../12_Application-Software/04_Combustion/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCmbEst` contains two estimates that are independent of each other:

- the **cylinder pressure** at crank angles that a caller requests
- the **centre of combustion** of each cylinder

This page shows which component does which part. The equations of the models are not part of it.

##### Position
Cluster *Combustion System*. The package supports others. It does not control anything itself.

```mermaid
flowchart LR
    AIR["Air model values,<br/>engine speed"] --> MDL["NeoCmbPMdl_PCalcn:<br/>pressure model"]
    INJ["NeoInjSys:<br/>planned injections"] --> CHR["NeoCmbPMdl_InjChartc:<br/>describe injections"]
    CHR --> MDL
    HYD["NeoInjHyd:<br/>caller"] -->|"crank angles"| ADP["NeoCmbPMdl_Adpr:<br/>request desk"]
    ADP --> MDL
    MDL -->|"pressures"| ADP
    ADP -->|"pressures"| HYD
    SPD["Prepared signal of<br/>the crankshaft speed"] --> POS["NeoCmbPosn_CalcPosn:<br/>centre of combustion"]
    POS --> CTL["NeoCmbCtl"]
    classDef app fill:#cfe8ff,color:#152f43
    class AIR,MDL,INJ,CHR,HYD,ADP,SPD,POS,CTL app
```
*Two separate paths: the pressure is calculated on request, the centre of combustion goes to the combustion control.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoCmbPMdl_Adpr` | Request desk of the pressure model. Callers hand in crank angles and collect the pressures |
| `NeoCmbPMdl_InjChartc` | Describes the planned injections in the form that the model needs |
| `NeoCmbPMdl_PCalcn` | The pressure model |
| `NeoCmbPosn_CalcPosn` | The estimated centre of combustion |
| Axis-point folder, folder for global definitions | Sizes of maps, and shared constants |
| `__` folders | Shared headers, one folder for each group and one for the whole package |

`PMdl` in a name stands for the pressure model and `Posn` for the position of the combustion. This is enough to find
the right half of the package.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). The origin of the code is
different for each part:

- The **pressure model** and the **estimated centre** are drawn as graphical models. A tool turns each drawing into
  the `.c` file. A change belongs in the model, and not in the C code.
- The **request desk** and the **description of the injections** each have a small script next to the code. The script
  creates the `*_neoparvar.xml` description of the component. So this description is also a result and not a source.

##### Configuration and generated output
The project configuration is in `NeoConf/NeoCmbEst_NeoConf`. It holds a constant for the size of the request buffer.
This is a typical value for a project: it depends on how many requests the callers have, and the package cannot know
this.

Calibration data holds the values of the models. System constants select parts of the package when the software is
built.

##### Interfaces in and out
- **In**: planned injections from `NeoInjSys`, values from `NeoInjHyd` and `NeoFlSply`, engine speed and position from
  `NeoEpm`, values of the air model, and values from `NeoCmbCtl`. The estimate of the centre does not read the speed from
  `NeoEpm` directly. It gets a signal that another package has already prepared.
- **Function interface**: `NeoInjHyd` calls the request desk. The injection hydraulics needs the pressure in the
  cylinder, because this pressure acts against the fuel.
- **Out**: the estimated centre of combustion. `NeoCmbCtl` takes it in its component `NeoCmbSig_CoorrAg`.

The two kinds of interface are different. A function call gives an answer to a question. A message gives the latest
value to everybody.

##### Scheduling
The calculation is **engine-synchronous**. Both estimates belong to one combustion, and a planned injection has a
fixed crank angle. A request must therefore be complete before the angle at which the caller needs the answer.

##### AUTOSAR mapping
AUTOSAR knows the engine speed and position as a common input for functions of the engine (EXP_AIPowertrain 5.3.1). It
has no standard interface for a pressure model. In a new design, the request desk could be a client-server interface,
because it answers a question.

##### Related topics
- [NeoCmbCtl](01_NeoCmbCtl.md): the control that reads the estimated centre
- [Combustion](../../../12_Application-Software/04_Combustion/README.md): what the centre of combustion means
- [Fuel and injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md): the caller of the pressure
  model
- [Air system packages](../../02_Air-System/README.md): the source of the air values

#### 4. Elsewhere
A model that replaces a sensor is often called a virtual sensor. The same idea is used for temperatures and for forces
on a tyre.

### Summary Section
<!-- Written by me, from memory, after practising. -->
