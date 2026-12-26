---
id: atlas-device-encapsulation-n-01-neoairsnsr
title: "NeoAirSnsr — air mass, air pressure and humidity as physical values"
kind: package
packages: [NeoAirSnsr, NeoDELib, NeoDASrvLib, NeoTDev]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoAirSnsr, path: "NeoAirSnsr/NeoAFS_DD" }
    - { package: NeoAirSnsr, path: "NeoAirSnsr/NeoAFS_VD" }
    - { package: NeoAirSnsr, path: "NeoAirSnsr/NeoCACDsP_DD" }
    - { package: NeoAirSnsr, path: "NeoAirSnsr/NeoEnvP_VD" }
    - { package: NeoAirSnsr, path: "NeoAirSnsr/__NeoAirSnsr" }
status: reviewed
---

# Cornell Notes

## Topic: NeoAirSnsr — air mass, air pressure and humidity as physical values

### Cue Column
- Which signals of the air path come from this package?
- Why does the air mass flow need an engine-synchronous part?
- Where do I look for the temperature of the air?
- Which folders are libraries and not devices?
- What does a driver part do when the sensor itself is a generated one?

### Notes Section

#### 1. Essence
An engine controller must know how much air reaches the cylinders. It measures the air mass flow or calculates it from
pressures. The pressure of the surrounding air and its humidity change with height and weather, so they are measured
too.
General topic: [Sensors](../../../../../02_Software/12_Sensors-and-Actuators/01_Sensors/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoAirSnsr` turns the electrical signals of the air path into physical values that can be trusted: **air mass flow**,
**charge air pressure**, **ambient pressure** and **humidity**. It follows the [common
pattern](../README.md#the-common-pattern) of this cluster.

One thing is easy to miss: the **temperatures** of the air are not here. They are in `NeoTDev`.

##### Position
Cluster *Device Encapsulation*. The package lies between the IO services and the functions of the air system.

```mermaid
flowchart LR
    SIG["Sensor signals<br/>from pins or buses"] --> DD["Driver parts<br/>NeoAFS_DD, NeoCACDsP_DD"]
    LIB["NeoDELib:<br/>generated standard sensors"] --> DD
    DD --> VD["Virtual devices<br/>NeoAFS_VD, NeoEnvP_VD"]
    T["NeoTDev:<br/>air temperatures"] --> VD
    VD --> AIR["NeoAirMod, NeoBstCtl"]
    VD --> OTH["NeoExhMod, NeoEngStrt,<br/>NeoInjSet and others"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class DD,VD,T,LIB,AIR,OTH app
    class SIG ecu
```
*A driver part can start from a raw signal or from a generated standard sensor. The users see no difference.*

##### Folder tree
| Folder or group | Role |
|---|---|
| `NeoAFS_DD`, `NeoAFS_VD` | Air mass flow: conversion, then checked value. More folders next to them hold additional jobs for this signal |
| `NeoCACDsP_DD`, `NeoCACDsP_VD` | Charge air pressure |
| `NeoEnvP_DD`, `NeoEnvP_VD` | Ambient pressure. A separate folder holds its diagnosis |
| `NeoHumEnv_DD`, `NeoHumEnv_VD` | Humidity. The virtual device calculates the water content of the air |
| Other device folders | Further pressures, and the checks of the pressure signals |
| Library folders | Shared functions: average, gradient, range checks, diagnosis of analogue and digital inputs |
| `__NeoAirSnsr` and other `__` folders | Shared headers and data |

##### Files by role
The file roles are those of the common pattern. Three things are special here:

- **Library folders** have no process. Their functions are called by the devices of this package.
- Some folders bring a small `*_ecucvalues.arxml` file with a fixed part of a basic software configuration, for
  example for non-volatile data.
- The air mass and the ambient pressure have extra files with data for the fault memory.

##### Configuration and generated output
The package has no folder in `NeoConf`. System constants select the kind of sensor when the software is built.
Calibration data holds the curves. Generated standard sensors are configured in `NeoConf/NeoDELib`, and `NeoCACDsP_DD`
reads the result of such a sensor. So if the raw value of the charge air pressure is wrong, look there first.

##### Interfaces in and out
- **In**: raw signals from the IO services, results of generated sensors, temperatures from `NeoTDev`, engine position
  from `NeoEpm`.
- **Out**: air mass flow, pressures and humidity, each with a status or a signal quality. Main readers are
  `NeoAirMod`, `NeoBstCtl`, `NeoExhMod`, `NeoTDev`, `NeoEngStrt` and `NeoInjSet`.

##### Scheduling
Pressures and the general part of the air mass flow run in a fast task, humidity in a slower one, and parts for
long-term checks in the slowest tasks. The air mass flow also has a part in the **engine-synchronous** tasks. The flow pulses with the strokes of
the engine, so a correct average needs a full segment of the crankshaft.

##### AUTOSAR mapping
The split into driver part and virtual device fits the device driver and virtual device of the AUTOSAR pattern
(TR_AIDesignPatternsCatalogue 3.4). The components are of the older kind with messages and processes, and not
sensor-actuator component types.

##### Related topics
- [Air system](../../../12_Application-Software/02_Air-System/README.md): what the functions do with these values
- [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md): the device
  encapsulation layer
- [Air system packages](../../02_Air-System/README.md) of this atlas

#### 4. Elsewhere
In a simple controller one function often reads the sensor, applies the curve and sets a default value on a failure.

### Summary Section
<!-- Written by me, from memory, after practising. -->
