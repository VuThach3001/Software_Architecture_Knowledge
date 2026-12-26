---
id: atlas-device-encapsulation-n-10-neohegn
title: "NeoHEGN — the NOx sensor with its lambda signal"
kind: package
packages: [NeoHEGN, NeoEGSPrepn, NeoEGSDia, NeoComVeh]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoHEGN, path: "NeoHEGN/__NeoHEGN" }
status: reviewed
---

# Cornell Notes

## Topic: NeoHEGN — the NOx sensor with its lambda signal

### Cue Column
- Which signals can one NOx sensor deliver?
- What is special about a sensor with its own electronics?
- Why does the sensor need a heater control in the ECU?
- Who prepares the signals for the control functions?

### Notes Section

#### 1. Essence
A **NOx sensor** measures nitrogen oxides in the exhaust gas. Its ceramic element works only when it is hot, so it has
a heater. Such a sensor usually has its own small electronics and sends the results as messages on a bus. From the
same element it can also deliver a **lambda signal**, which tells how much oxygen is left.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoHEGN` encapsulates the **heated NOx sensor with its lambda signal**. The name stands for *heated exhaust-gas
sensor for NOx*. It turns the messages of the sensor into physical values, controls when the heater may run, and
provides the status of the sensor.

This page describes purpose and structure only. It does not say how many sensors a product has or where they are, and
it leaves out how the diagnosis works.

##### Position
Cluster *Device Encapsulation*. The package is the first element of a chain: device, preparation, use.

```mermaid
flowchart LR
    SEN["Sensor with its<br/>own electronics"] <-->|"bus messages"| COM["NeoComVeh"]
    COM --> ACQ["Acquisition of<br/>NOx and lambda"]
    HTR["Heater control"] --> COM
    ACQ --> PREP["NeoEGSPrepn:<br/>signal preparation"]
    ACQ --> DIA["Diagnosis parts<br/>of the package"]
    DIA --> DSM["Fault management"]
    PREP --> USE["Control functions of<br/>the exhaust system"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef mcal fill:#ffd6d6,color:#512321
    class ACQ,HTR,DIA,PREP,USE app
    class COM,DSM ecu
    class SEN mcal
```
*The signals come in as messages, and the release of the heater goes out as a message. There is no analogue input.*

##### Folder tree
| Group | Role |
|---|---|
| Adapter | Prepares common inputs for the other parts, such as the exhaust-gas flow, and passes status values on |
| Acquisition of NOx, acquisition of lambda | Turn the values from the bus messages into physical signals with a status |
| NOx mass flow | Calculates a mass flow from the concentration and the exhaust-gas flow |
| Heater control | Decides when the sensor may heat |
| Diagnosis parts | Electrical state, heater and signal, one folder for each subject |
| Class libraries | Code that several parts share |
| `__NeoHEGN` | Shared headers and data |

The folder names follow one scheme: the name of the package, then the job.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). Because one component can serve
several sensors of the same kind, much of the code is written as a **class**: one function, and one set of data for
each sensor. Two folders also bring a small `*_ecucvalues.arxml` file with fixed configuration values for the basic
software.

##### Configuration and generated output
The package has no folder in `NeoConf`. System constants select which parts are built. The messages are defined in the
network data of `NeoComVeh`. The calibration data of the package holds the project values. So a change of the sensor
type can touch three places: network data, system constants and calibration.

##### Interfaces in and out
- **In**: the messages of the sensor from the communication, and values about the exhaust gas from `NeoExhMod`, for
  example temperature, pressure and flow. They tell the package in which conditions the sensor works.
- **Out**: NOx concentration, lambda signal and status. The main reader is `NeoEGSPrepn`. A few values go directly to
  `NeoEGSDia` and `NeoPFlt`.
- **Out**: the command for the heater, back to the sensor.

A control function should read the prepared value of `NeoEGSPrepn` and not the output of the device.

##### Scheduling
The signal path runs in a fast task. The slower parts, for example the heater control, run in a slow task. The
adapter has a process at the beginning and one later in the fast task. The first one prepares common inputs, and the
last one passes on status values that the other components have formed.

##### AUTOSAR mapping
In the AUTOSAR pattern the electrical driver is the lowest layer of a sensor. Here this layer is inside the sensor
itself, and the ECU starts with received signals. Driver part and virtual device still exist as roles
(TR_AIDesignPatternsCatalogue 3.4), but the folder names do not show them.

##### Related topics
- [NeoEGSDia](05_NeoEGSDia.md): further diagnosis of exhaust-gas sensor signals
- [Exhaust system packages](../../04_Exhaust-System/README.md) of this atlas
- [Communication services](../../../11_Basic-Software/04_Com-Services/README.md): how a signal comes out of a message

#### 4. Elsewhere
Sensors with their own electronics are common today. The software in the controller then receives messages, and most
of the signal processing is in the sensor.

### Summary Section
<!-- Written by me, from memory, after practising. -->
