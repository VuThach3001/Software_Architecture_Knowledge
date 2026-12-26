---
id: atlas-exhaust-system-n-02-neoegspm
title: "NeoEGSPM — the soot sensor"
kind: package
packages: [NeoEGSPM, NeoPFlt, NeoComVeh, NeoExhMod, NeoSysB]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoEGSPM, path: "NeoEGSPM/__NeoEGSPM" }
    - { package: NeoConf, path: "NeoConf/NeoEGSPM" }
status: reviewed
---

# Cornell Notes

## Topic: NeoEGSPM — the soot sensor

### Cue Column
- What does the "PM" in the name mean?
- Which groups of folders does the package have?
- How do the sensor values come into the package?
- Which package uses the results?

### Notes Section

#### 1. Essence
A **soot sensor** tells whether soot is in the exhaust gas. A common type has two electrodes on a ceramic. Soot
settles between them and forms a path for a small current. Then a heater burns the soot away, and the sensor can start
again. So the sensor does not give a continuous value. It works in cycles, and software has to lead it through them.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoEGSPM` contains everything about the **soot sensor**. *PM* stands for *particulate matter*. It does not mean
"power management". The package has four jobs:

- take over the values of the sensor and of its surroundings,
- calculate values that the sensor does not measure,
- coordinate the work of the sensor,
- diagnose the sensor.

A project chooses if it has such a sensor. This page shows the structure and leaves out how the sensor is controlled
and checked.

##### Position
Cluster *Exhaust System*. The sensor has its own electronics, so its values come as messages.

```mermaid
flowchart LR
    COM["NeoComVeh:<br/>messages of the sensor"] --> INP["Input interface"]
    SUR["NeoExhMod, NeoTDev:<br/>exhaust gas, temperatures"] --> INP
    INP --> CAL["Calculation<br/>and model"]
    CAL --> COO["Coordination"]
    COO --> OUT["Output interface"]
    OUT -->|"requests"| COM
    OUT -->|"values"| PF["NeoPFlt:<br/>particulate filter"]
    INP --> MON["Diagnosis parts"]
    MON --> DSM["Fault management"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cdd fill:#fff3b0,color:#4a3f10
    class SUR,INP,CAL,COO,OUT,MON,PF app
    class COM,DSM svc
```
*The interface folders form the border of the package. Everything between them works with values of the package
itself.*

##### Folder tree
The group is part of the folder name. It stands directly after the name of the package.

| Group | Role |
|---|---|
| `NeoEGSPMIf` | Interfaces. One folder for values of the ECU, one for messages of the sensor electronics, one for the status of the sensor and one for the outputs |
| `NeoEGSPMCalc` | Calculations, such as the exhaust-gas flow at the sensor and a model of the sensor temperature |
| `NeoEGSPMCoor` | Coordination of the sensor work: the states, and the rules between them |
| `NeoEGSPMMon` | Diagnosis, one folder for each subject |
| `NeoEGSPMSrv` | Services for a diagnostic tester |
| `NeoEGSPM_Ini` | Common initialisation |
| `__NeoEGSPM` | Shared data of the package |

Start with the interface folders. They show in one place what the package receives and what it gives away.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). Almost every folder contains
one `.c` file and its descriptions. The folders of the diagnosis group also bring XML files with entries for the fault
management. One calculation folder has a small `*_ecucvalues.arxml` file with values for the basic software.

##### Configuration and generated output
The folder `NeoConf/NeoEGSPM` holds a configuration file for the service that passes on the identification of the
sensor software. The sensor has its own electronics, so it also has its own software with an own identification.

The `*_ecucvalues.arxml` file registers the package as a user of the state control `neo_SyC` in `NeoSysB`. The build
writes the matching header to `_neoout`. The same mechanism is used in [NeoDnoxCtl](01_NeoDnoxCtl.md).

The messages of the sensor are not configured here. They belong to the network data of `NeoComVeh`.

##### Interfaces in and out
- **In**: the messages of the sensor from `NeoComVeh`.
- **In**: temperature, pressure and flow of the exhaust gas from `NeoExhMod`, further temperatures from `NeoTDev`, and
  the battery voltage from `NeoElDev`.
- **In and out**: `NeoPFlt` sends requests to the sensor and reads its results.
- **Out**: messages to the electronics of the sensor.
- **Out**: results of the checks, for the fault management.

Other packages should read only the values of the output interface. The values inside the package can change with the
next version.

##### Scheduling
All components run in the same slow task. This is enough, because soot collects slowly. Within the task the order
matters: inputs come first, then calculation and coordination, then the outputs. In addition, the components have a
process for the initialisation.

##### AUTOSAR mapping
In the AUTOSAR design pattern for sensors, a driver part turns a raw value into a physical value, and a virtual device
judges it (TR_AIDesignPatternsCatalogue 3.4). Here the electrical part is inside the sensor. The input interface takes
the place of the driver part. Coordination and services go beyond this pattern.

##### Related topics
- [NeoPFlt](10_NeoPFlt.md): the particulate filter, which uses the results
- [NeoEGSPrepn](03_NeoEGSPrepn.md): preparation of NOx and oxygen signals
- [Fault management](../../../11_Basic-Software/09_Fault-Management/README.md): where the results of the checks go
- [Communication services](../../../11_Basic-Software/04_Com-Services/README.md): how a value comes out of a message

#### 4. Elsewhere
Laboratories measure soot with other methods, for example with a filter paper or with light.

### Summary Section
<!-- Written by me, from memory, after practising. -->
