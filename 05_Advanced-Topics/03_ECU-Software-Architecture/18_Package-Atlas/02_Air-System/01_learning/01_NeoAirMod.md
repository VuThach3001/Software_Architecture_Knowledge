---
id: atlas-air-system-n-01-neoairmod
title: "NeoAirMod — the model of the air path"
kind: package
packages: [NeoAirMod, NeoAirSnsr, NeoTDev, NeoExhMod, NeoBstCtl]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3, 5.3.3" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod/__NeoAirMod" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoAirMod_If" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoASMod_AxisPoints" }
status: reviewed
---

# Cornell Notes

## Topic: NeoAirMod — the model of the air path

### Cue Column
- Why does an engine controller calculate values that it could measure?
- Which folder tells me the building blocks of the model?
- Where do I change the size of a map, and where its values?
- Who reads the values of the air model?

### Notes Section

#### 1. Essence
The controller must know how much air is in a cylinder. A sensor in the intake pipe does not tell this exactly,
because the pipes store air while the pressure changes. A **model** of the air path closes this gap. It calculates
masses, pressures and temperatures at places where no sensor sits.
General topic: [Air system](../../../12_Application-Software/02_Air-System/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoAirMod` is the package of the **air model**. It has three jobs:

- It describes the building blocks of the model and brings them together.
- It adapts some model values for other packages.
- It contains monitoring functions for parts of the air path.

This page shows where things are. It does not describe how a product calculates or monitors.

##### Position
Cluster *Air System*. The model stands between the sensors of the air path and all functions that need air values.

```mermaid
flowchart LR
    SEN["NeoAirSnsr, NeoTDev:<br/>measured values"] --> MOD["Building blocks<br/>of the air model"]
    ENG["NeoEpm, NeoInjSys:<br/>speed, fuel quantity"] --> MOD
    ENG --> MON
    MOD --> IF["NeoAirMod_If:<br/>adapted values"]
    MOD --> USE["NeoCmbEst, NeoLamAd,<br/>NeoTDev and others"]
    IF --> EXH["NeoExhMod,<br/>NeoEGSPrepn"]
    MOD --> MON["Monitoring<br/>functions"]
    SEN --> MON
    MON --> DSM["Fault management"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    class SEN,ENG,MOD,IF,USE,EXH,MON app
    class DSM svc
```
*Most readers take a value directly from the model. Some values pass the adapter first.*

##### Folder tree
| Folder or group | Role |
|---|---|
| `__NeoAirMod` | Common headers, and the file that puts the processes of the package into the schedule |
| `__NeoAirMon` | Common header of the monitoring functions |
| `NeoAirMod_If` | Interface component. It adapts model values for other packages |
| `NeoASMod_AxisPoints` and similar folders | Constants for the sizes of curves and maps |
| A folder for global definitions | Constants that several blocks share |
| Monitoring folders | One folder for each monitoring function |

Start with the header `neoairmod.h`. Its include list names the building blocks, for example the turbocharger, the
pipe volumes, the filling of the cylinders and a pressure observer.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). In addition:

- The monitoring folders have configuration files for the **fault memory**. They name the faults and the functions
  that depend on them.
- One configuration file in `__NeoAirMod` lists places where a test tool may replace a model value during development.

##### Configuration and generated output
The package has no folder in `NeoConf`, and no C code is generated for it.

| I want to change ... | Place |
|---|---|
| The set of building blocks | System constants, when the software is built |
| The size of a map | Axis-point folder, then a new build |
| The values in a map | Calibration data, no new build |

A project also chooses where the algorithm of a block comes from. It can be an own component or shared software. The
readers do not see the difference, because the names of the values stay the same.

##### Interfaces in and out
- **In**: pressures and air mass flow from `NeoAirSnsr`, temperatures from `NeoTDev`, engine speed from `NeoEpm`, fuel
  quantity from `NeoInjSys`, and the operating mode from `NeoCoEng`.
- **Out**: the values of the model. They share the prefix `NeoASMod`. Examples of readers are `NeoCmbEst`, `NeoLamAd`,
  `NeoExhMod`, `NeoPFlt` and `NeoTDev`.
- **Out**: values of the interface component, for `NeoExhMod` and `NeoEGSPrepn`.
- **Out**: results of the monitoring functions, for the fault management.

The prefix shows the subject of a value. It does not prove that the value is calculated in this package: some values
with this prefix come from `NeoExhMod`. Look at the export list in the `*_neoparvar.xml` files.

##### Scheduling
All parts are periodic, and none follows the crank angle. The interface component runs in a faster task than the
monitoring functions. Like other components with a diagnosis, some monitoring functions also have a process that runs
when the fault memory is cleared.

##### AUTOSAR mapping
AUTOSAR places all functions for the operation of the engine in one composition, *Combustion Engine* (EXP_AIPowertrain
5.3). Common data such as the ambient air pressure have application interfaces there (5.3.3). How a function uses them
is left open, so a model of the air path is project-specific software.

##### Related topics
- [NeoBstCtl](02_NeoBstCtl.md) and [NeoBstSet](03_NeoBstSet.md): the control of the boost pressure
- [Air system](../../../12_Application-Software/02_Air-System/README.md): the general idea
- [Device encapsulation packages](../../08_Device-Encapsulation/README.md): the sensors in front of the model
- [Exhaust system packages](../../04_Exhaust-System/README.md): `NeoExhMod`, the neighbour on the exhaust side

#### 4. Elsewhere
Small engine controllers often have no such model. They use the sensor value and a correction map. This is simpler,
but it fits less well while the pressure changes.

### Summary Section
<!-- Written by me, from memory, after practising. -->
