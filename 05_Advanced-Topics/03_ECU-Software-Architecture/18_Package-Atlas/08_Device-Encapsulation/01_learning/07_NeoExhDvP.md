---
id: atlas-device-encapsulation-n-07-neoexhdvp
title: "NeoExhDvP — exhaust pressure as a checked value"
kind: package
packages: [NeoExhDvP, NeoDELib, NeoExhDvT, NeoHEGN]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoExhDvP, path: "NeoExhDvP/__NeoExhDvP" }
status: reviewed
---

# Cornell Notes

## Topic: NeoExhDvP — exhaust pressure as a checked value

### Cue Column
- What does a differential pressure sensor measure?
- Why does a small pressure difference need an offset correction?
- Which folder forms the measured value, and which one corrects it?
- Which package holds the exhaust temperatures?

### Notes Section

#### 1. Essence
A **differential pressure sensor** measures the difference between two points with one element. In an exhaust system
the difference across a component depends on the gas flow and on how much this component resists the flow. The
difference can be small, so even a small **offset**, a wrong value at zero, matters.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoExhDvP` encapsulates **pressure sensors in the exhaust**, such as a differential pressure sensor. The abbreviation
stands for *exhaust devices, pressure*. The sister package [NeoExhDvT](08_NeoExhDvT.md) does the same job for
temperatures.

The package provides a pressure value that is corrected and filtered. What this value says about a component of the
exhaust system is decided elsewhere. This page describes only purpose and structure.

##### Position
Cluster *Device Encapsulation*, between the device library and the functions of the exhaust system.

```mermaid
flowchart LR
    LIB["Sensor signal, or a<br/>standard sensor<br/>of NeoDELib"] --> DD["Driver part:<br/>measured value"]
    DD --> VD["Virtual device:<br/>correct and filter"]
    OFS["Offset<br/>calculation"] --> VD
    DD --> OFS
    NV["Non-volatile<br/>memory"] <--> OFS
    DD --> PL["Plausibility"]
    PL --> DSM["Fault<br/>management"]
    VD --> USE["Functions of the<br/>exhaust system"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class LIB,DD,VD,OFS,PL,USE app
    class NV,DSM ecu
```
*The special part of this package is the offset path: it is calculated beside the main path and used in the virtual
device.*

##### Folder tree
The device folders are described in words, because their names tell the place of a sensor.

| Folder | Role |
|---|---|
| Driver part | Forms the measured pressure, from the signal of the sensor or from a generated standard sensor, in the number formats that the package needs |
| Virtual device | Applies the offset, filters, and provides the value for others |
| Offset calculation | Finds the offset of the sensor and stores it in non-volatile memory |
| Plausibility | Judges whether the value fits the situation |
| Axis points | Common axis points for the maps and curves of the package |
| `__NeoExhDvP` and one more `__` folder | Shared headers and data |

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). Two details are worth knowing:

- The folder with the **axis points** contains only data. Several maps share these axis points, so they are defined
  once.
- The driver part can offer the same pressure in two **resolutions**. One is for the functions that need fine steps,
  the other has the established name and format.

##### Configuration and generated output
The package has no folder in `NeoConf`, and it generates nothing itself. System constants select the parts that are
built: the kind of sensor, the offset calculation, the plausibility. If a project uses a standard sensor, this sensor
is an entry in `NeoConf/NeoDELib`, and its C files are in `_neoout`. The offset and filter data are calibration data
of this package.

##### Interfaces in and out
- **In**: the measured pressure and its status. The package also reads engine state, temperatures and ambient
  conditions from `NeoCoEng`, `NeoTDev`, `NeoAirSnsr` and `NeoExhDvT`.
- **Out**: the corrected and filtered pressure with a signal quality. `NeoExhDvT` reads values of this package, and so do
  functions of the exhaust system. Some readers exist only in some variants.
- **Both ways**: a few values are stored in non-volatile memory, so they are available again after the next start.

##### Scheduling
The driver part runs in a fast task. Correction and filter run in a slower one. The slow parts of offset and
plausibility run in the slowest task of the package. The package also has processes for the initialisation and for a cleared fault
memory. Nothing is bound to the crank angle.

##### AUTOSAR mapping
Driver part and virtual device match two layers of the AUTOSAR pattern (TR_AIDesignPatternsCatalogue 3.4). The
electrical layer is in the IO services, or in the generated sensor if there is one.

##### Related topics
- [NeoDELib](04_NeoDELib.md): the generated standard sensor
- [NeoExhDvT](08_NeoExhDvT.md): exhaust temperatures
- [NeoAirSnsr](01_NeoAirSnsr.md): pressures of the air path

#### 4. Elsewhere
Offset correction at a known zero is usual for every sensor of small pressure differences, for example in ventilation
systems.

### Summary Section
<!-- Written by me, from memory, after practising. -->
