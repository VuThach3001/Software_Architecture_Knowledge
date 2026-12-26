---
id: atlas-exhaust-system-n-10-neopflt
title: "NeoPFlt — functions for the particulate filter"
kind: package
packages: [NeoPFlt, NeoEGSPM, NeoExhMgT, NeoExhMod, NeoComEOL]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3" }
  code:
    - { package: NeoPFlt, path: "NeoPFlt/__NeoPFlt" }
    - { package: NeoPFlt, path: "NeoPFlt/NeoPFlt_TempDesVal" }
status: reviewed
---

# Cornell Notes

## Topic: NeoPFlt — functions for the particulate filter

### Cue Column
- Why does a particulate filter need software?
- Which questions does the package answer?
- Who turns the desired temperature into heat?
- Which package reads the soot sensor?

### Notes Section

#### 1. Essence
A **particulate filter** holds back the soot of the engine. The soot stays in the filter, so it has to be burned from
time to time. This is called **regeneration**, and it needs a hot exhaust. Software has to know the state of the
filter, ask for heat and check whether the filter still works.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoPFlt` is the package for a **particulate filter**. It has five subjects:

| Subject | Question |
|---|---|
| Desired temperature | How warm should the exhaust be for the filter? |
| Soot model | How much soot does the engine produce? |
| Diagnosis | Does the filter hold back the soot? |
| Driver information | What should the driver see? |
| Service values | What does the workshop read or write? |

The package does not heat, and it does not drive a sensor. This page is a map. It does not describe when a filter is
regenerated or how it is judged.

##### Position
Cluster *Exhaust System*. The package works closely with the soot sensor and with the temperature control.

```mermaid
flowchart LR
    SEN["NeoEGSPM:<br/>soot sensor"] <-->|"requests, results"| DIA["Diagnosis"]
    ENG["NeoEpm, NeoCoEng,<br/>NeoExhMod: engine<br/>and exhaust"] --> SOT["Soot model"]
    SOT --> DIA
    ENG --> TMP["Desired<br/>temperature"]
    TMP --> TMG["NeoExhMgT:<br/>temperature control"]
    DIA --> DSM["Fault management"]
    SRV["Service values"] <--> TST["Diagnostic<br/>tester"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cdd fill:#fff3b0,color:#4a3f10
    classDef neu fill:#e0e0e0,color:#222222
    class SEN,ENG,SOT,DIA,TMP,TMG,SRV app
    class DSM svc
    class TST neu
```
*The package asks and judges. The soot sensor and the temperature control do the work in the exhaust.*

##### Folder tree
| Group | Role |
|---|---|
| `NeoPFlt_TempDesVal` | Desired temperatures for the control of the exhaust temperature |
| Monitoring folders | A soot model, and the diagnosis of the filter |
| Regeneration folder | Information for the driver about a regeneration |
| Service folder | Values for a diagnostic tester |
| Initialisation folder | Common start values |
| Axis-point folder | Constants for the sizes of curves and maps |
| `__NeoPFlt` | Common header and shared data of the package |
| Further folders with `__` | Headers of single groups |

The header in `__NeoPFlt` includes the headers of the components. It is a good place to start.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). Two points are special:

- The components come from different modelling tools. The files next to the `.c` file therefore do not have the same
  names everywhere, but their roles are the same.
- Configuration files in `__NeoPFlt` list places where a test tool may replace a value during development.

##### Configuration and generated output
The package has no folder in `NeoConf` with its name, and the build generates only the usual data headers for it. A
project can add a header with adapted data in an adapter folder of `NeoConf`.

| I want to change ... | Place |
|---|---|
| Which parts are built | System constants, then a new build |
| The size of a map | Axis-point folder, then a new build |
| A desired temperature | Calibration data, no new build |
| The entry of a fault | Configuration of the fault management |

##### Interfaces in and out
- **In**: results of the soot sensor from `NeoEGSPM`. In the other direction go requests to the sensor.
- **In**: prepared NOx and oxygen values from `NeoEGSPrepn`, temperatures and flow from `NeoExhMod`.
- **In**: speed and state of the engine from `NeoEpm` and `NeoCoEng`, temperatures from `NeoTDev`.
- **In**: an estimate of the soot in the filter. It reaches the package as a value with a fixed name, and a project
  chooses the source.
- **Out**: desired temperatures for `NeoExhMgT`.
- **Out**: notices about service values for `NeoComEOL`.
- **Out**: results of the diagnosis, for the fault management.

##### Scheduling
All components run in a slow task. Soot collects over a long time, and temperatures change slowly. The package
also has processes for the initialisation.

##### AUTOSAR mapping
AUTOSAR counts such functions to the composition *Combustion Engine* (EXP_AIPowertrain 5.3) and leaves their content
open. The results of the diagnosis correspond to events of the diagnostic event manager (`Dem`). The service values
correspond to data elements of the diagnostic communication manager (`Dcm`).

##### Related topics
- [NeoEGSPM](02_NeoEGSPM.md): the soot sensor
- [NeoExhMgT](05_NeoExhMgT.md): control of the exhaust temperature
- [Device encapsulation packages](../../08_Device-Encapsulation/README.md): `NeoExhDvP`, the exhaust pressure
- [Fault management](../../../11_Basic-Software/09_Fault-Management/README.md): where the results go

#### 4. Elsewhere
Filters for dust in factories have the same questions: how full is the filter, when should it be cleaned, and is it
still intact.

### Summary Section
<!-- Written by me, from memory, after practising. -->
