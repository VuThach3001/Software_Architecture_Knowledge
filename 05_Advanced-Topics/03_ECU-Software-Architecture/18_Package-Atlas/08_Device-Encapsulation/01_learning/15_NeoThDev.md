---
id: atlas-device-encapsulation-n-15-neothdev
title: "NeoThDev — fan, coolant valve and cabin heater"
kind: package
packages: [NeoThDev, NeoThS, NeoDASrvLib, NeoComVeh]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoThDev, path: "NeoThDev/NeoFan_DD" }
    - { package: NeoThDev, path: "NeoThDev/__NeoThDev" }
status: reviewed
---

# Cornell Notes

## Topic: NeoThDev — fan, coolant valve and cabin heater

### Cue Column
- Which three devices does the package support?
- What does the software know about a fan on a bus?
- Why does a coolant valve store data for the next trip?
- Where is the decision how much cooling is needed?

### Notes Section

#### 1. Essence
A **thermal system** moves heat: a fan blows air through the radiator, and valves send the coolant to the engine, the
radiator or the heater of the cabin. Many of these parts have their own electronics. The controller sends a wish and
receives a feedback.
General topic: [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoThDev` encapsulates devices of the thermal system:

1. the **fan**: how strongly does it work at the moment?
2. a **coolant valve**: bring it to the wanted angle and observe it,
3. a **heater of the cabin**: is it active?

The decision how much cooling is needed is not made here. It belongs to the functions of the thermal system.
`NeoThS` is a neighbour in this area: it gives the thermal answer for start-stop.

##### Position
Cluster *Device Encapsulation*. The devices are connected mostly by bus messages and not by pins.

```mermaid
flowchart LR
    COM["NeoComVeh:<br/>feedback on the bus"] --> FAN["NeoFan_DD"]
    COM --> VLV["Device of the<br/>coolant valve"]
    COM --> CAB["Device of the<br/>cabin heater"]
    T["NeoTDev:<br/>coolant temperature"] --> VLV
    LIB["NeoDASrvLib:<br/>single steps"] --> VLV
    FAN --> USE["NeoElSS, NeoFlSply,<br/>NeoTDev and others"]
    CAB --> USE
    VLV --> NV["Non-volatile<br/>memory"]
    VLV --> CMD["Wanted angle<br/>for the valve"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cfg fill:#e6d9ff,color:#302448
    class FAN,VLV,CAB,T,USE,CMD app
    class COM,NV ecu
    class LIB cfg
```
*Fan and heater deliver only a status. The valve is the one device with a command and a memory.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoFan_DD` | Turns the reported fan speed into a drive level in percent |
| Coolant valve | Wanted angle, status and stored data of the valve |
| Cabin heater | Tells whether the heater of the cabin is active |
| Diagnosis folders | Diagnosis of the devices, separate from their signal path |
| `__NeoThDev` | Shared data of the package |

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). The components for fan and heater
are very short. They check whether the received signal is valid and convert it. The component of the valve is much
longer. Its method is written as an internal class, with the data of the valve kept apart from the code.

##### Configuration and generated output
The package has no folder in `NeoConf`, and no C code is generated for it. System constants select which devices
are built in. The messages are part of the network data in `NeoComVeh`. The curve from speed to percent is
calibration data.

##### Interfaces in and out
- **In**: reported fan speed, valve angle and heater state, each with the status of the message.
- **Out**: drive level of the fan. A function that calculates the load of the electrical system or of the engine can
  use it.
- **Out**: activity of the heater. It brings additional heat into the coolant.
- **Stored**: the valve counts its changes of position and keeps this and other data over the trip.

`NeoElSS`, `NeoFlSply` and `NeoTDev` read values of this package.

##### Scheduling
All parts run in time-based tasks. The valve has a
process for the initialisation, because it reads the stored data before its first movement.

##### AUTOSAR mapping
For an actuator the AUTOSAR pattern goes from the wanted value to the output (TR_AIDesignPatternsCatalogue 3.4). With
a smart actuator the lowest layer is a message, and the electronics of the device do the rest.

##### Related topics
- [NeoDASrvLib](03_NeoDASrvLib.md): cleaning movement and counter for the valve
- [NeoTDev](14_NeoTDev.md): the coolant temperature
- [Powertrain and vehicle packages](../../07_Powertrain-and-Vehicle/README.md) of this atlas

#### 4. Elsewhere
Fans with their own electronics also exist in computers. They receive a wanted speed and report the real one.

### Summary Section
<!-- Written by me, from memory, after practising. -->
