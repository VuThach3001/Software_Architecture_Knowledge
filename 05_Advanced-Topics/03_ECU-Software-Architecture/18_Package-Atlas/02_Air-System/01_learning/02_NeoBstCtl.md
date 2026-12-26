---
id: atlas-air-system-n-02-neobstctl
title: "NeoBstCtl — control of the boost pressure"
kind: package
packages: [NeoBstCtl, NeoBstSet, NeoAirMod, NeoAirSnsr, NeoDELib]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "6.3.3" }
  code:
    - { package: NeoBstCtl, path: "NeoBstCtl/__NeoBstCtl" }
    - { package: NeoBstCtl, path: "NeoBstCtl/NeoTCPrt_ChrgNoiDet" }
    - { package: NeoBstCtl, path: "NeoBstCtl/NeoTCPrt_ChrgNoiCtl" }
    - { package: NeoBstCtl, path: "NeoBstCtl/NeoBstCtl_IfAdpr" }
status: reviewed
---

# Cornell Notes

## Topic: NeoBstCtl — control of the boost pressure

### Cue Column
- What is the difference between `NeoBstSet` and `NeoBstCtl`?
- Which building blocks does a boost control have?
- Which two components protect the air path against noise?
- Which package moves the actuator to its position?

### Notes Section

#### 1. Essence
A turbocharger uses the energy of the exhaust gas to press more air into the engine. The control compares the measured
**boost pressure** with its set point and changes the position of an actuator at the turbocharger. This is a closed
loop. When the air flow through the compressor drops quickly, the charge air can make a noise.
General topics: [Air system](../../../12_Application-Software/02_Air-System/README.md) and [PID
controller](../../../../../02_Software/14_Control-Theory/01_PID-Controller/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoBstCtl` is the package of the **boost pressure control**. It brings the building blocks of the closed loop
together. It also contains own components against **noise in the charge-air path**.

This page describes the structure. It leaves out the control law and the conditions of a product.

##### Position
Cluster *Air System*. The diagram shows the general design of such a control: a set point goes into the loop, the loop
asks for a position, and a device function moves the actuator.

```mermaid
flowchart LR
    SET["NeoBstSet:<br/>set point"] --> CTL["Building blocks<br/>of the closed loop"]
    SEN["NeoAirSnsr:<br/>measured pressure"] --> CTL
    DRV["NeoPwrTrn, NeoInjSys:<br/>drivetrain, fuel quantity"] --> DET["NeoTCPrt_ChrgNoiDet:<br/>detect"]
    SEN --> DET
    DET -->|"status"| REQ["NeoTCPrt_ChrgNoiCtl:<br/>request positions"]
    REQ --> CTL
    CTL --> ACT["Device functions<br/>of the actuators"]
    DET --> IF["NeoBstCtl_IfAdpr:<br/>signal quality"]
    classDef app fill:#cfe8ff,color:#152f43
    class SET,SEN,DRV,CTL,DET,REQ,ACT,IF app
```
*The request that avoids noise goes into the control blocks, and not directly to an actuator.*

##### Folder tree
| Folder | Role |
|---|---|
| `__NeoBstCtl` | Common headers, the schedule file of the package, and lists for tests |
| `NeoTCPrt_ChrgNoiDet` | Detects that the protection against noise is needed |
| `NeoTCPrt_ChrgNoiCtl` | Turns this status into requests for positions |
| `NeoBstCtl_IfAdpr` | Interface adapter. It reports the status of the noise protection as a signal quality |
| Axis-point folder | Sizes of curves and maps |
| Folder for global definitions | Constants that several blocks share |

The header `neobstctl.h` names the blocks of the loop: a coordinator, the pre-control, the governor, models of
compressor and turbine, and the monitoring.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). Two things are worth
knowing:

- Detection and request are **two components** with one status between them. So each part can be tested and calibrated
  alone.
- The file with the signal quality belongs to the adapter. Other functions can ask for this quality in the fault
  management. They do not need to know the boost control.

##### Configuration and generated output
The package has no folder in `NeoConf`, and no C code is generated for it. System constants select the building
blocks, and a project chooses for each block an own algorithm or shared software. Calibration data holds the maps. The
axis-point folder holds only their sizes.

The actuators are not configured here. `NeoDELib` is the library for device functions of sensors and actuators, and it
has its own project configuration.

##### Interfaces in and out
- **In**: boost pressure, ambient pressure and air mass from `NeoAirSnsr`, engine speed from `NeoEpm`, fuel quantity
  from `NeoInjSys`, the state of the drivetrain from `NeoPwrTrn`, operating mode from `NeoCoEng`.
- **In**: the set point of the pressure. It is the job of the blocks in `NeoBstSet`.
- **Out**: requests for positions, for the control blocks.
- **Out**: the status of the noise protection. `NeoInjSys` also reads it.

##### Scheduling
The components have an initialisation and a periodic process. They are not bound to the crank angle. In general, a
pressure in a pipe changes more slowly than the position of an actuator, so the outer loop can be the slower one.

The schedule file of the package is `neobstctl_neoparvar.xml`. Some blocks also stand in the schedule file of
`NeoBstSet`. So search both files when you look for a process.

##### AUTOSAR mapping
AUTOSAR does not define a boost control. It only names the boost pressure as an example: *overboost* is a state with a
higher maximum torque for a limited time (EXP_AIPowertrain 6.3.3). The components are of the older kind with messages
and processes.

##### Related topics
- [NeoBstSet](03_NeoBstSet.md): the set point
- [NeoAirMod](01_NeoAirMod.md): the model of the air path
- [Device encapsulation packages](../../08_Device-Encapsulation/README.md): pressure sensors, and `NeoDELib` for the
  actuators
- [Air system](../../../12_Application-Software/02_Air-System/README.md): how a boost control works in general

#### 4. Elsewhere
The split into set point, control and actuator is common for every controlled quantity, for example for the room
temperature in a building. Other designs calculate the position from an inverse model of the turbocharger.

### Summary Section
<!-- Written by me, from memory, after practising. -->
