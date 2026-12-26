---
id: atlas-device-encapsulation-n-08-neoexhdvt
title: "NeoExhDvT — exhaust temperatures and the temperature field"
kind: package
packages: [NeoExhDvT, NeoDELib, NeoExhMod]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoExhDvT, path: "NeoExhDvT/__NeoExhDvT" }
status: reviewed
---

# Cornell Notes

## Topic: NeoExhDvT — exhaust temperatures and the temperature field

### Cue Column
- Why are the driver parts here only adapters?
- What is a temperature field?
- Why does a function use an index and not the name of a sensor?
- How does a value of the exhaust model reach a sensor device?
- Which packages read the field?

### Notes Section

#### 1. Essence
Exhaust gas can be very hot, and many functions protect parts or need a certain temperature to work. A temperature can
be **measured** or **calculated by a model**. The model can also replace a measured value that is wrong.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoExhDvT` encapsulates the **temperature sensors in the exhaust**. The abbreviation stands for *exhaust devices,
temperature*. The package has two results:

1. single temperatures under fixed names, each with a signal quality,
2. a **temperature field**: one array with the exhaust temperatures and some temperatures of neighbouring systems.

##### Position
Cluster *Device Encapsulation*. The package connects the generated sensors and the exhaust models with many users.

```mermaid
flowchart LR
    MOD["NeoExhMod:<br/>temperature models"] --> IFA["Adapter for<br/>model values"]
    IFA -->|"model value"| LIB["NeoDELib:<br/>generated<br/>standard sensors"]
    LIB --> DD["Driver parts:<br/>adapters"]
    DD --> FLD["Temperature<br/>field"]
    TD["NeoTDev:<br/>air temperatures"] --> FLD
    DD --> MON["Monitoring"]
    FLD -->|"by index"| USE["NeoExhMgT, NeoInjSet,<br/>NeoTME and others"]
    DD -->|"by name"| USE
    classDef app fill:#cfe8ff,color:#152f43
    class LIB,DD,MOD,IFA,FLD,TD,MON,USE app
```
*The generated sensors do the work, and the driver parts publish the results. A user reads a temperature by name, or
selects one from the field with an index.*

##### Folder tree
The device folders are described in words, because their names tell the place of a sensor.

| Folder or group | Role |
|---|---|
| Driver parts | One folder for each supported place. Takes the value of the generated sensor and publishes it under the established name, with a quality |
| Temperature field | Writes the temperatures into one array. A smaller array holds pressures |
| Monitoring | Compares temperatures with expected values |
| Adapter for model values | Selects a value of the exhaust model and passes it to a generated sensor |
| Axis points | Common axis points for maps and curves |
| `__NeoExhDvT` | Shared headers and data |

There is no folder with the usual ending for a virtual device. The generated standard sensor already contains this
stage.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). The driver parts are very short.
Such a file changes the **number format**: the generated sensor calculates with floating-point numbers, and many older
functions expect fixed-point numbers with a fixed name. The file with the temperature field is longer, because it
handles all places.

##### Configuration and generated output
The package has no folder in `NeoConf`. Three places decide together:

- `NeoConf/NeoDELib` lists the standard sensors and their features.
- System constants say which places are built into the software.
- Calibration data of a *user* contains the index into the field.

So the source of a temperature can be changed for one function without new code. Which places a product uses is a
project decision.

##### Interfaces in and out
- **In**: temperatures and status from the generated sensors, model values from `NeoExhMod`, temperatures of the air
  path from `NeoTDev`.
- **Out by name**: single temperatures, for functions that belong to one place.
- **Out by index**: the temperature field. Readers are for example `NeoExhMgT`, `NeoInjSet`, `NeoTME`, `NeoAirMod` and
  `NeoPFlt`.

If a function shows a strange exhaust temperature, first look up its index. Often the sensor is right and the function
simply reads another element.

##### Scheduling
Driver parts, adapters and field run in the same task, and the monitoring runs in a slower one. The order inside
the first task matters. The driver parts come first, then the field. In the opposite order the field would hold values
from the last run.

##### AUTOSAR mapping
The field has no counterpart in AUTOSAR. A software component would offer each temperature at a port, and a connector
would select the source at build time. The index makes the same choice with calibration data.

##### Related topics
- [NeoDELib](04_NeoDELib.md): the generated standard sensor
- [NeoTDev](14_NeoTDev.md): temperatures of coolant, oil and air
- [Exhaust system packages](../../04_Exhaust-System/README.md) of this atlas

#### 4. Elsewhere
An array of signals with an index in the parameters is a usual way to keep the source of a value open, also in
industrial controllers.

### Summary Section
<!-- Written by me, from memory, after practising. -->
