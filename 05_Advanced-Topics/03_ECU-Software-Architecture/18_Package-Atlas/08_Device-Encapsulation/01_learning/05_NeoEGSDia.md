---
id: atlas-device-encapsulation-n-05-neoegsdia
title: "NeoEGSDia — checking the signals of exhaust-gas sensors"
kind: package
packages: [NeoEGSDia, NeoEGSPrepn, NeoHEGN]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoEGSDia, path: "NeoEGSDia/__NeoEGSDia" }
status: reviewed
---

# Cornell Notes

## Topic: NeoEGSDia — checking the signals of exhaust-gas sensors

### Cue Column
- Which question does this package answer about a sensor?
- How does it differ from `NeoHEGN` and `NeoEGSPrepn`?
- Which three parts does the package have?
- Who receives the results?

### Notes Section

#### 1. Essence
A sensor in the exhaust gas works in a hard environment and ages. Electrical checks find a broken wire, but not a
sensor that still delivers a signal of poor quality. A separate function therefore looks at the **signal** itself.
General topic: [Fault management](../../../11_Basic-Software/09_Fault-Management/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoEGSDia` contains the diagnosis of the signals of exhaust-gas sensors. It supports oxygen signals and NOx signals.
NOx is the short name for nitrogen oxides.

The package does not read a sensor and does not form the value for the control functions. It only judges a value that
already exists. This page describes the structure. It leaves out how the checks work and when they run.

##### Position
Cluster *Device Encapsulation*. The package stands beside the main signal path and not in it.

```mermaid
flowchart LR
    DEV["NeoHEGN:<br/>sensor device"] --> PREP["NeoEGSPrepn:<br/>signal preparation"]
    PREP -->|"value"| USE["Control functions<br/>of the exhaust system"]
    PREP -->|"signals and status"| DIA["NeoEGSDia:<br/>judge the signals"]
    CO["NeoCoEng, NeoEpm:<br/>engine state"] --> DIA
    DIA -->|"results"| PREP
    DIA --> DSM["Fault management"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class DEV,PREP,USE,DIA,CO app
    class DSM ecu
```
*The upper path carries the value. The diagnosis takes a copy of the signals and gives back a result.*

##### Folder tree
The folder names start with a prefix that tells the part. The table describes the parts in words.

| Part | Role |
|---|---|
| Common part | Class libraries for checks that several sensors need, and a service folder that collects the general inputs |
| Part for NOx signals | Checks for a NOx signal, with its own service folder |
| Part for oxygen signals | Checks for the oxygen or lambda signal, with its own service folder and class library |
| `__NeoEGSDia` | Shared data and headers of the package |

Look at the service folder first. It shows in one place what a part receives from outside.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). Two things are special:

- **Class libraries** hold the check itself. A component that uses it adds the data of one signal. In this way the
  same check serves different sensors.
- Several folders contain additional XML files that describe their results for the **fault memory** and for diagnostic
  services.

##### Configuration and generated output
The package has no folder in `NeoConf`. System constants select which parts are built, and calibration data holds the
values. Both are decisions of a project. The faults themselves are listed in the configuration of the fault
management, not here. After a new result was added in this package, the entry there is needed too.

##### Interfaces in and out
- **In**: signals and status of the sensors, almost all from `NeoEGSPrepn`, some directly from `NeoHEGN`. General
  values about engine and injection come from packages such as `NeoCoEng`, `NeoEpm` and `NeoInjSys`.
- **Out**: results for the fault management, and status values that go back to `NeoEGSPrepn`.
- **Both ways**: status values are exchanged with the coordination of the engine. The decision about the operation of
  the engine stays there.

##### Scheduling
The components run in time-based tasks of different speed. None of them is bound to the crank angle. The common
service folder has a process in each of these tasks. The service folders for NOx and oxygen signals need only one. As in
the other device packages, some components also react when the fault memory is cleared.

##### AUTOSAR mapping
In AUTOSAR a component reports the result of a check to the diagnostic event manager (`Dem`). The function inhibition
manager (`FiM`) tells a component whether it may run. The checks themselves are application software, and AUTOSAR does
not standardise them. In the sensor pattern this work belongs to the virtual device (TR_AIDesignPatternsCatalogue
3.4). Here it has a package of its own.

##### Related topics
- [NeoHEGN](10_NeoHEGN.md): the device of the NOx sensor
- [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md): what the signals are
  used for
- [Exhaust system packages](../../04_Exhaust-System/README.md) of this atlas

#### 4. Elsewhere
The separation between "use a signal" and "judge a signal" is a general principle. It also exists outside of vehicles,
for example in process plants.

### Summary Section
<!-- Written by me, from memory, after practising. -->
