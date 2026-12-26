---
id: atlas-exhaust-system-n-09-neooxicat
title: "NeoOxiCat — model values for the oxidation catalyst"
kind: package
packages: [NeoOxiCat, NeoExhMod, NeoExhDvT, NeoExhMgT, NeoComEOL]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3" }
  code:
    - { package: NeoOxiCat, path: "NeoOxiCat/__NeoOxiCat" }
    - { package: NeoOxiCat, path: "NeoOxiCat/NeoOxiCat_AxisPoints" }
status: reviewed
---

# Cornell Notes

## Topic: NeoOxiCat — model values for the oxidation catalyst

### Cue Column
- Which gases react in an oxidation catalyst?
- Which kinds of values does the package offer?
- Which packages deliver the temperatures?
- What does an adapter folder do?

### Notes Section

#### 1. Essence
An **oxidation catalyst** helps carbon monoxide (CO) and hydrocarbons (HC) to react with the oxygen of the exhaust
gas. The reaction produces heat. The part of a gas that disappears is called the **conversion**. No usual sensor of a
vehicle measures it directly, so software has to estimate it.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoOxiCat` offers **values about an oxidation catalyst** to other functions:

- a model value about the conversion of hydrocarbons,
- status and temperature values under fixed names,
- a service value that a diagnostic tester can read and write.

The model of the temperatures is not here. It belongs to `NeoExhMod`. This page does not describe how the conversion
is calculated or judged. A project chooses which devices a vehicle has.

##### Position
Cluster *Exhaust System*. The package takes temperatures and flow from its neighbours and adds the view of this one
device.

```mermaid
flowchart LR
    MOD["NeoExhMod:<br/>flow, model temperatures"] --> CNV["Conversion<br/>model"]
    SEN["NeoExhDvT:<br/>measured temperatures"] --> CNV
    TMG["NeoExhMgT:<br/>desired temperature"] --> CNV
    CNV --> USE["Model value:<br/>conversion"]
    ADP["Adapter:<br/>values under<br/>fixed names"] --> TMG
    TST["Diagnostic<br/>tester"] <--> SRV["Service value"]
    SRV --> EOL["NeoComEOL:<br/>service coordination"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cdd fill:#fff3b0,color:#4a3f10
    classDef neu fill:#e0e0e0,color:#222222
    class MOD,TMG,CNV,USE,ADP,SRV app
    class SEN ecu
    class EOL svc
    class TST neu
```
*The package has three independent parts: the conversion model, the adapter and the service value.*

##### Folder tree
| Folder or group | Role |
|---|---|
| Conversion model | Calculates the model value about the hydrocarbons |
| `NeoOxiCat_Adapt` | Adapter. It offers values of the subject under fixed names |
| Service value | Exchanges a value with a diagnostic tester |
| `NeoOxiCat_AxisPoints` | Constants for the sizes of curves and maps |
| `__NeoOxiCat` | Common header and shared data |

An **adapter folder** is a border. Other packages read a name, for example a desired temperature of the catalyst. They
do not need to know which component or which project part stands behind it.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). The components are generated
from function models, so each folder has one `.c` file, its headers and its descriptions. The axis-point folder
contains only a description file, because it defines constants and no code.

##### Configuration and generated output
The package has no folder in `NeoConf`, and the build generates only the usual data headers for it.

| I want to change ... | Place |
|---|---|
| Which parts are built | System constants, then a new build |
| The size of a curve | `NeoOxiCat_AxisPoints`, then a new build |
| Which temperature of the exhaust line is used | Calibration data, no new build |
| The values in a curve | Calibration data, no new build |

The third line is possible because temperatures come as a field value. [NeoExhMod](06_NeoExhMod.md) explains this
form.

##### Interfaces in and out
- **In**: flow and model temperatures of the exhaust gas from `NeoExhMod`.
- **In**: measured temperatures from `NeoExhDvT`, and the desired temperature from `NeoExhMgT`.
- **Out**: values of the adapter, for example for `NeoExhMgT`.
- **Out**: the model value about the conversion.
- **Out**: the notice about a new service value for `NeoComEOL`.

`NeoExhMgT` is on both sides. It can read a wish of this package, and it gives back the temperature that it has
chosen.

##### Scheduling
All components run in a slow task, because the temperature of a catalyst changes slowly. The conversion model also has
a process for the initialisation. The functions for the tester are called by the diagnosis when a tester asks.

##### AUTOSAR mapping
AUTOSAR counts such functions to the composition *Combustion Engine* (EXP_AIPowertrain 5.3) and gives no structure for
a catalyst. The service value corresponds to a data element that a tester reads and writes through the diagnostic
communication manager (`Dcm`).

##### Related topics
- [NeoExhMod](06_NeoExhMod.md): temperatures and flow
- [NeoExhMgT](05_NeoExhMgT.md): control of the exhaust temperature
- [NeoPFlt](10_NeoPFlt.md): the particulate filter
- [Diagnostic communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): how a tester reaches a
  function

#### 4. Elsewhere
Chemical plants use catalysts too, and a gas analyser can measure the conversion there.

### Summary Section
<!-- Written by me, from memory, after practising. -->
