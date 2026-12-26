---
id: atlas-powertrain-and-vehicle-n-08-neovehm
title: "NeoVehM — wheel torque, engine load and special modes"
kind: package
packages: [NeoVehM, NeoComVeh, NeoPwrTrn, NeoVehC]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.2, 5.4.1, 6.3.4" }
  code:
    - { package: NeoVehM, path: "NeoVehM/NeoCoVMD_TrqDesCoord" }
    - { package: NeoVehM, path: "NeoVehM/NeoVMD_CalcTrqRat" }
    - { package: NeoVehM, path: "NeoVehM/NeoCoVeh_ModeCoord" }
    - { package: NeoVehM, path: "NeoVehM/__NeoCoVeh" }
status: reviewed
---

# Cornell Notes

## Topic: NeoVehM — wheel torque, engine load and special modes

### Cue Column
- Which value about the vehicle motion does this package provide?
- What does `NeoVMD_CalcTrqRat` really deliver?
- Which folder coordinates the special modes of the vehicle?
- Where is the vehicle speed, if not here?

### Notes Section

#### 1. Essence
A wish about the movement of a vehicle can be written as a **torque at the wheels**. This quantity does not depend on
the gear, so it is a good common language between driver, vehicle and engine. In AUTOSAR a positive value drives the
wheels, and a negative value means that the wheels drive the powertrain (EXP_AIPowertrain 3.2).
General topic: [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoVehM` has two subjects. For the **vehicle motion** it provides the desired torque at the wheels and a load value
of the engine. For the **vehicle as a whole** it coordinates the special modes of the vehicle.

A name can mislead here. The package does not provide the vehicle speed or the acceleration. These values come from
`NeoVehDev`. This page describes the structure only.

##### Position
Cluster *Powertrain and Vehicle*, between the vehicle communication and the functions that plan torque or react to a
mode.

```mermaid
flowchart LR
    COM["NeoComVeh:<br/>vehicle signals"] --> TRQ["NeoCoVMD_TrqDesCoord:<br/>desired wheel torque"]
    COM --> LOA["NeoVMD_CalcTrqRat:<br/>engine load value"]
    COM --> MOD["NeoCoVeh_ModeCoord:<br/>special modes"]
    GEN["General state:<br/>NeoCoEng, NeoPwrTrn"] --> MOD
    TRQ --> USE["Functions that need<br/>torque or load"]
    LOA --> USE
    MOD --> ALL["Functions that<br/>know a mode"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class TRQ,LOA,MOD,GEN,USE,ALL app
    class COM ecu
```
*The upper two paths belong to the motion, the lower one to the modes. They share a package but no data.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoCoVMD_TrqDesCoord` | Provides the desired torque at the wheels |
| `NeoVMD_CalcTrqRat` | Provides a load value of the engine |
| `NeoCoVeh_ModeCoord` | Coordinates special modes of the vehicle |
| Folder with additions to the modes | Parts that a project can add for its own needs |
| `__NeoCoVeh`, `__NeoVMD`, `__NeoVehM` | Shared headers, descriptions and configuration items |

`CoVMD` is the coordinator for vehicle motion demands, `VMD` the vehicle motion demand itself, and `CoVeh` the vehicle
coordinator.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). All components were generated from
function models. The size of the C files differs very much. The two motion components are short. The coordination of
the modes is one of the largest files of the cluster, because it handles several modes.

For the modes read the description file first. The generated C file is hard to read from top to bottom.

##### Configuration and generated output
The package has no folder in `NeoConf`. System constants decide which modes are built, and calibration data adapts
them. A project chooses the modes that it needs. The signals for torque and load are defined in the network data of
`NeoComVeh`.

##### Interfaces in and out
- **In**: signals from `NeoComVeh` for torque, load and modes.
- **In**: general state for the modes, for example from `NeoCoEng` and `NeoPwrTrn`.
- **Out**: desired torque at the wheels with a fixed unit and sign.
- **Out**: load value of the engine.
- **Out**: state of the special modes, for other functions of the application.

Read the output before you trust a name. *TrqRat* in `NeoVMD_CalcTrqRat` sounds like a ratio between two torques, but
the folder provides the load of the engine. The ratio between engine and wheel torque is in `NeoPwrTrn`, in
`NeoPT_TrqRat`.

##### Scheduling
The motion values run in faster cyclic tasks, and the modes in a slow one. A torque request changes with every
movement of the pedal, but a vehicle mode changes rarely. Nothing is bound to the crank angle.

##### AUTOSAR mapping
In AUTOSAR the driver request is a torque that a component derives from the pedal position (EXP_AIPowertrain 5.4.1).
Vehicle operation modes belong to the vehicle level and are outside of the powertrain interfaces (6.3.4). For modes
AUTOSAR Classic also has a standard module, the BSW Mode Manager. The components here have the older form with
processes and messages.

##### Related topics
- [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md): from an acceleration
  wish to a torque
- [NeoVehC](07_NeoVehC.md): data of the whole vehicle
- [NeoPwrTrn](04_NeoPwrTrn.md): torque ratio, gear and grip
- [Device encapsulation](../../08_Device-Encapsulation/README.md) with `NeoVehDev`: speed and acceleration
- [Mode management](../../../11_Basic-Software/01_Mode-Management/README.md): modes in the basic software

#### 4. Elsewhere
Some engine programs take the driver request directly as an engine torque. This is simpler, but the push at the wheels
then changes with each gear.

### Summary Section
<!-- Written by me, from memory, after practising. -->
