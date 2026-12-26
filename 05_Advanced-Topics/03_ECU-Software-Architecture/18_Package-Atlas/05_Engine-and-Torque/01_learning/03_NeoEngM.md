---
id: atlas-engine-and-torque-n-03-neoengm
title: "NeoEngM — helpers around the engine mechanics and the oil service"
kind: package
packages: [NeoEngM, NeoOil, NeoTDev, NeoCoEng]
sources:
  code:
    - { package: NeoEngM, path: "NeoEngM/__NeoEngM" }
    - { package: NeoEngM, path: "NeoEngM/__NeoOilCtl" }
    - { package: NeoEngM, path: "NeoEngM/NeoOilLfT_Cal" }
    - { package: NeoEngM, path: "NeoEngM/NeoOilQl_ParSet" }
status: reviewed
---

# Cornell Notes

## Topic: NeoEngM — helpers around the engine mechanics and the oil service

### Cue Column
- Which functions belong to the "mechanics" of an engine?
- What is the border between `NeoEngM` and `NeoOil`?
- Why are friction and engine speed not here?
- Why can most of this package run slowly?

### Notes Section

#### 1. Essence
Around the moving parts of an engine there are helpers that demand no torque and no fuel. Some support the
lubrication, others belong to the crankcase and the parts around it. The oil itself is a wearing part, so software can
estimate when it must be changed.
General topic: [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoEngM` collects such functions around the engine mechanics. By role there are three groups: lubrication, crankcase and
oil service. They are largely independent of each other. Some folders serve optional devices, and a project chooses if it
has such a device. This page does not list them.

Two things that the name suggests are not here. The engine speed comes from `NeoEpm`. The drag loss of the engine is a
value of the torque path.

##### Position
Cluster *Engine and Torque*, application layer. The package reads many values and has few readers.

```mermaid
flowchart LR
    TMPS["NeoTDev:<br/>temperatures"] --> CMF["Lubrication and<br/>crankcase"]
    STM["NeoCoEng:<br/>state and mode"] --> CMF
    OILV["NeoOil:<br/>level, pressure"] --> SRV["Oil service"]
    TMPS --> SRV
    CMF --> ACT["Actuators"]
    CMF <--> OILV
    SRV --> DSP["Display and<br/>workshop"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class TMPS,CMF,STM,OILV,SRV app
    class ACT,DSP ecu
```
*Two independent halves: helpers for the mechanics above, oil service below.*

##### Folder tree
| Folders | Role |
|---|---|
| Folder with the prefix `NeoLub_` | Lubrication |
| Folders for the crankcase and the parts around it | Helpers for optional devices |
| `NeoOilCtl_...` | Filling of the oil |
| `NeoOilQl_ParSet`, `NeoOilLfT_Cal` | Ageing of the oil and the remaining distance and time |
| `NeoSLmpCtl_...` | Prepares values for the oil and service display |
| Axis point folder | Shared axis points for maps |
| Folders with `__` | Shared headers and data |

The prefixes help: `NeoLub` stands for lubrication, and names with `Oil` or `SLmp` belong to the oil and its service.

##### Files by role
The roles are those of the [common pattern](../README.md#the-common-pattern). A suffix `_DD` marks a
component that drives an output. The cluster [Device encapsulation](../../08_Device-Encapsulation/README.md) explains this
pattern.

##### Configuration and generated output
The package has no folder in `NeoConf` and no generator of its own. System constants select the parts for the
equipment of a project, and calibration data holds curves and intervals. Values such as the state of the oil must survive
a restart. Such values are kept in non-volatile memory, see
[Memory stack](../../../11_Basic-Software/02_Memory-Stack/README.md).

##### Interfaces in and out
- **In**: temperatures from `NeoTDev`, level and pressure of the oil from `NeoOil`, engine state and mode from `NeoCoEng`,
  speed from `NeoEpm`, torque from `NeoTME`, and the time since the last run from `NeoEngTmr`.
- **Out**: demands for actuators, the state of the lubrication function to `NeoOil`, and the remaining distance and time
  until the next oil service to the vehicle network.

The link to `NeoOil` goes in both directions. The lubrication function reads oil values, and the oil package
reads its state. If you change one side, check the other one too.

##### Scheduling
Temperatures and the condition of the oil change slowly. Most components therefore run in a slow time-based task. None of
them must fit a single combustion.

##### AUTOSAR mapping
The application interfaces of AUTOSAR do not describe these helpers one by one. The package is an application component of
the older kind, with messages and processes. Only the driver part of a device has a clear counterpart, the sensor and
actuator components.

##### Related topics
- [Device encapsulation](../../08_Device-Encapsulation/README.md): `NeoOil` with the oil sensors and the pressure control
- [NeoEngTmr](05_NeoEngTmr.md): running times and off-times
- [Powertrain and vehicle packages](../../07_Powertrain-and-Vehicle/README.md): neighbours around the engine

#### 4. Elsewhere
Many vehicles offer a flexible service interval. The method differs between products, but the idea is the same: estimate the
ageing of the oil from the way the engine is used.

### Summary Section
<!-- Written by me, from memory, after practising. -->
