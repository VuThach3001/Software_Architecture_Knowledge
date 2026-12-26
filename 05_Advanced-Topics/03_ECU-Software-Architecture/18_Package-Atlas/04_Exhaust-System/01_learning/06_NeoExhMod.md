---
id: atlas-exhaust-system-n-06-neoexhmod
title: "NeoExhMod — the model of the exhaust line"
kind: package
packages: [NeoExhMod, NeoExhDvT, NeoHEGN, NeoEGSPrepn, NeoAirMod]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3" }
  code:
    - { package: NeoExhMod, path: "NeoExhMod/__NeoExhMod" }
    - { package: NeoExhMod, path: "NeoExhMod/NeoExhMod_Lib" }
    - { package: NeoExhMod, path: "NeoExhMod/NeoExhMod_If" }
status: reviewed
---

# Cornell Notes

## Topic: NeoExhMod — the model of the exhaust line

### Cue Column
- Which quantities does an exhaust model describe?
- What is a field value, and why is it practical?
- Why do so many packages depend on this one?
- Which file lists the building blocks?

### Notes Section

#### 1. Essence
A sensor measures at one place. But many functions need the state of the exhaust gas at other places, or earlier than
a sensor can show it. An **exhaust model** calculates it. Typical quantities are mass flow, temperature, pressure and
composition of the gas.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoExhMod` is the **model of the exhaust line**. It is a supplier: it controls nothing, but many packages read its
values. It has three jobs:

- It calculates or collects temperatures, flows and the composition of the exhaust gas.
- It offers them in one common form.
- It provides information that sensors in the exhaust need, for example whether water may still be in the pipe.

This page shows where to find things. The equations and the places of a product are not part of it.

##### Position
Cluster *Exhaust System*. The package stands between measured values and all functions behind the engine.

```mermaid
flowchart LR
    ENG["NeoEpm, NeoInjSys,<br/>NeoAirSnsr: engine and air"] --> MOD["Models"]
    TMP["NeoExhDvT, NeoTDev:<br/>measured temperatures"] --> MOD
    LIB["Library"] --> MOD
    MOD --> IF["Interface"]
    IF --> COL["Field values"]
    COL --> S["NeoHEGN, NeoEGSPrepn,<br/>NeoEGSPM: sensors"]
    COL --> C["NeoExhMgT, NeoPFlt,<br/>NeoOxiCat, NeoDnoxCtl"]
    IF --> E["NeoCoEng:<br/>engine coordination"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cdd fill:#fff3b0,color:#4a3f10
    class ENG,MOD,LIB,COL,IF,C,S,E app
    class TMP ecu
```
*The interface writes the results of many models into common fields. It also forms status values for the coordination of the engine. Readers do not need to know
which model delivers a value.*

##### Folder tree
| Group | Role |
|---|---|
| Model folders | Emissions of the engine, temperature of the pipes, start values of the temperatures, lambda, and similar subjects |
| Coordination (`NeoExhMod_Co`) | Sets the start values of the common fields and prepares the fuel quantities for the models |
| Interface (`NeoExhMod_If`) | Writes single model and sensor values into the common fields, and forms status values for other packages, such as the engine coordination |
| Library (`NeoExhMod_Lib`) | Functions that several models share |
| Support for sensors | Information about water in the pipe and about the time since the engine stopped |
| Tester communication | Values for a diagnostic tester |
| Axis-point folders and global definitions | Constants for the sizes of maps and fields |
| `__NeoExhMod` | Common headers and shared data |

Two prefixes occur, `NeoExhMod` and `NeoASMod`. The second one is also used in the package `NeoAirMod`.

A **field value** is an array. Each position stands for one place in the exhaust line. A reader does not take "the
temperature behind the turbine" by name. It takes the array and an index. The index is often a calibration value, so a
project can choose another place without a new build.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). Start with the header
`neoexhmod.h` in `__NeoExhMod`. Its include list names the building blocks. One configuration file in the same folder
lists places where a test tool may replace a model value during development.

##### Configuration and generated output
The package has no folder in `NeoConf`, and the build generates only the usual data headers for it. System constants
select the building blocks when the software is built. A block can also come from shared software of the project. The
readers do not notice this, because the names of the values stay the same.

| Question | Where to look |
|---|---|
| Which index is allowed in a field value? | Global definitions |
| How large is a map? | Axis-point folder |
| Which values are in the map? | Calibration data |

##### Interfaces in and out
- **In**: measured temperatures from `NeoExhDvT` and `NeoTDev`, air values from `NeoAirSnsr`, fuel quantity from
  `NeoInjSys`, engine speed from `NeoEpm`, and times from `NeoEngTmr`.
- **Out, for sensors**: flow, temperature and pressure for `NeoHEGN`, `NeoEGSPrepn` and `NeoEGSPM`.
- **Out, for functions**: values for `NeoExhMgT`, `NeoPFlt`, `NeoOxiCat` and `NeoDnoxCtl`, and status values for
  `NeoCoEng`.

`NeoExhDvT` appears on both sides. It measures temperatures for the model and also reads some values of it.

##### Scheduling
The components are spread over tasks of medium and slow speed. Flow and composition change quickly with the engine, so
they belong to the faster part. The temperature of a pipe changes slowly. Many components have a process for the
initialisation, because a model needs a good start value.

##### AUTOSAR mapping
AUTOSAR places the functions for the operation of the engine in the composition *Combustion Engine* (EXP_AIPowertrain
5.3). How an exhaust line is modelled is left to the project. In the older component style of this package the values
are messages, and the field values are messages with an array type.

##### Related topics
- [NeoExhMgT](05_NeoExhMgT.md): uses the temperatures
- [NeoEGSPrepn](03_NeoEGSPrepn.md): uses the flow at the sensors
- [Air system packages](../../02_Air-System/README.md): `NeoAirMod`, the model on the intake side
- [Device encapsulation packages](../../08_Device-Encapsulation/README.md): `NeoExhDvT`

#### 4. Elsewhere
On a PC the same exhaust line can be simulated with much finer models, which need too much computing time for an ECU.

### Summary Section
<!-- Written by me, from memory, after practising. -->
