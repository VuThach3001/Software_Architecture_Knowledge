---
id: atlas-device-encapsulation-n-16-neovehdev
title: "NeoVehDev — vehicle speed and acceleration"
kind: package
packages: [NeoVehDev, NeoComVeh, NeoEngDem]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoVehDev, path: "NeoVehDev/NeoVehV_VD" }
    - { package: NeoVehDev, path: "NeoVehDev/NeoLAS_VD" }
    - { package: NeoVehDev, path: "NeoVehDev/NeoLAS_Adapt" }
    - { package: NeoVehDev, path: "NeoVehDev/NeoTAS_VD" }
    - { package: NeoVehDev, path: "NeoVehDev/NeoTAS_Adapt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoVehDev — vehicle speed and acceleration

### Cue Column
- Which signals of the vehicle come from this package?
- Why does an acceleration sensor need learning?
- How can the software check an acceleration without a second sensor?
- What do the folders for pedals contain?

### Notes Section

#### 1. Essence
The engine controller needs to know how the vehicle moves: its **speed**, and its **acceleration** along and across
the road. Usually another control unit measures these values and sends them on a bus. An acceleration sensor also
feels gravity, so a slope or a tilted sensor gives an **offset**.
General topic: [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoVehDev` encapsulates the **signals of the vehicle movement**: speed, longitudinal acceleration and transverse
acceleration. It also holds shared data for the signals of the accelerator pedal and the brake, and it prepares one
request from the vehicle side.

It is a device package without a real pin. Most inputs arrive as messages, and the work is to check, correct and
provide them.

##### Position
Cluster *Device Encapsulation*, between the vehicle communication and the functions that need the movement of the
vehicle.

```mermaid
flowchart LR
    COM["NeoComVeh:<br/>vehicle signals"] --> V["NeoVehV_VD<br/>speed"]
    COM --> L["NeoLAS_VD<br/>longitudinal"]
    COM --> Q["NeoTAS_VD<br/>transverse"]
    COM --> D["Request from<br/>the vehicle"]
    COM -->|"wheel speed"| LA["NeoLAS_Adapt<br/>learn and correct"]
    L --> LA
    Q --> QA["NeoTAS_Adapt<br/>learn and correct"]
    D --> USE["NeoEngM, NeoOil,<br/>NeoEngDem and others"]
    V --> USE
    LA --> USE
    QA --> USE
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class V,L,Q,D,LA,QA,USE app
    class COM ecu
```
*Both acceleration signals pass two boxes. The first one takes the received value, and the second one learns the
offset and removes it.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoVehV_VD` | Vehicle speed, an acceleration that is calculated from it, and the detection of a standing vehicle |
| `NeoLAS_VD` | Longitudinal acceleration, along the road: takes the received value or a substitute |
| `NeoLAS_Adapt` | Learns the offset of this signal and provides the corrected value |
| `NeoTAS_VD` | Transverse acceleration, across the road: takes the received value or a substitute |
| `NeoTAS_Adapt` | Learns the offset of this signal and provides the corrected value |
| Folder for a vehicle request | Takes a request from the vehicle side and provides it for the engine functions |
| `__` folders | Shared headers and data for the signals of the accelerator pedal and the brake |

The names use `LAS` and `TAS` for the longitudinal and the transverse acceleration sensor. `V` is the usual symbol for
speed.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). There is no folder with the ending
`_DD`. The conversion from a raw value into a physical value was already done by the communication, so the package
starts with the virtual device.

##### Configuration and generated output
The package has no folder in `NeoConf`, and no C code is generated for it. The messages are defined in the network
data of `NeoComVeh`. Substitute values and the parameters of the learning are calibration data. A system constant can
remove a signal that a vehicle does not have.

##### Interfaces in and out
- **In**: speed and accelerations with the status of their messages, and the request from the vehicle.
- **Out**: vehicle speed. Very many functions of all domains read it.
- **Out**: corrected accelerations, for example for `NeoEngM` and `NeoOil`. The oil moves to one side of the sump in a
  fast curve, so an oil function wants to know about it.

How can an acceleration be checked without a second sensor? The change of the speed over time is also an acceleration.
`NeoLAS_Adapt` uses the wheel speed as its second source.

##### Scheduling
Speed, accelerations and the learning parts run in one cyclic task. The request from the vehicle runs in a faster
one. A vehicle changes its speed slowly compared with an engine, so nothing is bound to the crank angle.

##### AUTOSAR mapping
In AUTOSAR such signals arrive at a port of a component, and the RTE brings them from the communication. The package
uses messages of the older kind. Its job is that of a virtual device (TR_AIDesignPatternsCatalogue 3.4).

##### Related topics
- [Powertrain and vehicle packages](../../07_Powertrain-and-Vehicle/README.md) of this atlas
- [Communication services](../../../11_Basic-Software/04_Com-Services/README.md): signals and their status
- [NeoOil](11_NeoOil.md): one of the readers

#### 4. Elsewhere
Phones do the same: they learn the offset of their acceleration sensor and compare it with other sources of movement.

### Summary Section
<!-- Written by me, from memory, after practising. -->
