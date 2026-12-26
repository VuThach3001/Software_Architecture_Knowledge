---
id: atlas-exhaust-system-n-03-neoegsprepn
title: "NeoEGSPrepn — from a sensor signal to a value for a place"
kind: package
packages: [NeoEGSPrepn, NeoHEGN, NeoEGSDia, NeoExhMod]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoEGSPrepn, path: "NeoEGSPrepn/__NeoEGSPrepn" }
    - { package: NeoEGSPrepn, path: "NeoEGSPrepn/NeoEGSPrepn_ClassLib" }
    - { package: NeoEGSPrepn, path: "NeoEGSPrepn/NeoEGSPrepn_Srv" }
status: reviewed
---

# Cornell Notes

## Topic: NeoEGSPrepn — from a sensor signal to a value for a place

### Cue Column
- Why should a control function not ask for "sensor number two"?
- Which two views on a signal does the package offer?
- What does an adaptation correct?
- Who judges the signal, and who prepares it?

### Notes Section

#### 1. Essence
Sensors for NOx and oxygen deliver values with small errors, and the errors change with the age of the sensor. A
**preparation** corrects them. It has a second job that is just as useful: it separates the *sensor* from the *place*.
A control function wants to know "how much NOx is in front of the catalyst?". It should not care which sensor measures
it.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoEGSPrepn` prepares the **NOx and oxygen signals** of the exhaust-gas sensors for the rest of the software. It
offers each signal in two views:

| View | Question | User |
|---|---|---|
| By sensor | What does this sensor say, after correction? | Diagnosis and device packages |
| By place | What is the value at this point of the exhaust line? | Control functions and models |

A project chooses how many sensors it has and where they are. The package makes this choice invisible for the readers
of the second view. This page leaves out how the corrections work and when they run.

##### Position
Cluster *Exhaust System*. The package is the middle element of the chain device, preparation, use.

```mermaid
flowchart LR
    DEV["NeoHEGN:<br/>sensor device"] --> SIG["Signal parts:<br/>NOx and oxygen,<br/>by sensor"]
    MOD["NeoExhMod:<br/>exhaust-gas flow"] --> SIG
    ADP["Adaptation"] --> SIG
    SIG --> PLC["Place parts:<br/>value for a point of<br/>the exhaust line"]
    SIG --> DIA["NeoEGSDia:<br/>judge the signal"]
    DIA -->|"results"| SIG
    PLC --> USE["NeoSCRCat, NeoExhMgT,<br/>NeoPFlt and others"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cdd fill:#fff3b0,color:#4a3f10
    class MOD,ADP,SIG,PLC,USE,DIA app
    class DEV ecu
```
*The signal parts think in sensors, and the place parts think in positions. The place parts make the assignment visible
for the readers.*

##### Folder tree
The components start with the prefix `NeoEGSSig`. The table groups them by role.

| Group | Role |
|---|---|
| Signal parts | One folder for the NOx signal and one for the oxygen signal. They form a corrected value for each sensor |
| Adaptation parts | Learn the correction of a sensor, one folder for each kind of correction |
| Place parts | One folder for each place in the exhaust line that a user can ask for. They assign a sensor or a model value to it |
| `NeoEGSPrepn_Srv` | Service folder. It collects common inputs, for example the exhaust-gas flow at the sensors |
| `NeoEGSPrepn_ClassLib` | Code that several parts share |
| `__NeoEGSPrepn` | Shared data of the package |

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). One point is special here:
many components bring several XML files with diagnostic descriptions. They connect a prepared value with the fault
management, so that a reader also learns whether the value can be trusted.

##### Configuration and generated output
The package has no folder in `NeoConf`, and the build generates only the usual data headers for it.

| I want to change ... | Place |
|---|---|
| Which sensor serves a place | System constants, when the software is built |
| A correction | Calibration data, no new build |
| The type of a sensor | System constants. The device, the preparation and the diagnosis use the same ones |

The first line is the main idea of the package. A new position of a sensor changes the assignment, and not the control
functions.

##### Interfaces in and out
- **In**: raw signals and status from `NeoHEGN`. This is by far the largest input.
- **In**: results of the checks from `NeoEGSDia`, and the exhaust-gas flow from `NeoExhMod`.
- **In**: engine states and times, for example from `NeoCoEng` and `NeoEngTmr`.
- **Out**: signals for each sensor, mainly for `NeoEGSDia` and back to `NeoHEGN`.
- **Out**: values by place, for example for `NeoSCRCat`, `NeoExhMgT`, `NeoPFlt`, `NeoInjCor` and `NeoTME`.

Many values have a flag beside them that tells whether the value may be used. A reader has to look at both.

##### Scheduling
The signal parts and the place parts run in a fast task, because control functions need a fresh value. Sensors age
slowly, so the adaptation has parts in slower tasks.

##### AUTOSAR mapping
In the AUTOSAR pattern a virtual device offers a value that does not depend on the hardware
(TR_AIDesignPatternsCatalogue 3.4). The place parts follow the same idea and go one step further, because they even
hide *which* device delivers the value.

##### Related topics
- [Device encapsulation packages](../../08_Device-Encapsulation/README.md): `NeoHEGN` and `NeoEGSDia`
- [NeoSCRCat](11_NeoSCRCat.md), [NeoExhMgT](05_NeoExhMgT.md) and [NeoPFlt](10_NeoPFlt.md): readers of the values
- [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md): layers of a
  sensor

#### 4. Elsewhere
The step from "sensor" to "place" exists in many areas, for example in a building control that works with "temperature
of room 5" and not with "sensor 17".

### Summary Section
<!-- Written by me, from memory, after practising. -->
