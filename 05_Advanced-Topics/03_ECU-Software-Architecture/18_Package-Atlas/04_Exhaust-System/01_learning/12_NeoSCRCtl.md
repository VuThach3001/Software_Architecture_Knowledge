---
id: atlas-exhaust-system-n-12-neoscrctl
title: "NeoSCRCtl — diagnostic data of the SCR system"
kind: package
packages: [NeoSCRCtl, NeoDnoxCtl, NeoSCRDev, NeoDiaBas, NeoDiaApl]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.3" }
  code:
    - { package: NeoSCRCtl, path: "NeoSCRCtl/__NeoSCRCtl" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSCRCtl — diagnostic data of the SCR system

### Cue Column
- What does the name suggest, and what does the package hold?
- What is a parameter identifier?
- Which packages deliver the values?
- Where is the control of the dosing?

### Notes Section

#### 1. Essence
Emission law asks that a workshop or an inspector can read certain data of a vehicle with a normal scan tool. The data
have fixed numbers, the **parameter identifiers** (PID). A published standard, SAE J1979, defines them. Some of them
belong to the SCR system, which reduces nitrogen oxides (NOx) with urea.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSCRCtl` contains **diagnostic data and support functions of the SCR system**. The name sounds like the control of
the dosing, so this table shows the way:

| I look for ... | Package |
|---|---|
| Control of the dosing system | `NeoDnoxCtl` |
| Values about the catalyst | `NeoSCRCat` |
| Data of the SCR system for a scan tool | `NeoSCRCtl` |

The package collects values that already exist, brings them into the form of the diagnosis and offers them. This page
names the kinds of parts. It gives no list of the supported data.

##### Position
Cluster *Exhaust System*. The package stands between the functions of the SCR system and the diagnosis.

```mermaid
flowchart LR
    DNX["NeoDnoxCtl:<br/>dosing system"] --> DAT["Data for<br/>the scan tool"]
    DEV["NeoSCRDev:<br/>urea sensors"] --> DAT
    PRJ["Project software"] --> SUP["Support<br/>functions"]
    DAT --> DIA["NeoDiaBas, NeoDiaApl:<br/>diagnostic services"]
    SUP --> DIA
    SUP -->|"status"| DNX
    DIA <--> TST["Scan tool"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cdd fill:#fff3b0,color:#4a3f10
    classDef neu fill:#e0e0e0,color:#222222
    class DNX,DAT,SUP,PRJ app
    class DEV ecu
    class DIA svc
    class TST neu
```
*The package translates. It reads values of the SCR system and gives them the form that a scan tool expects.*

##### Folder tree
| Group | Role |
|---|---|
| Data folders | One folder for each group of data. They form the values for a parameter identifier |
| Support folders | Collect states, and prepare answers for a diagnostic service |
| `__NeoSCRCtl` | Common header and shared data |

The data folders have the number of the identifier in their name. So the way from a number in the standard to the
right folder is short.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). In the data folders look at
the `*_neospecdata.xml` and `*_confdata.xml` files. They connect a value with the diagnosis: its name, its length and
its scaling. The scaling comes from the standard, so the value in the message can look different from the value inside
the software.

##### Configuration and generated output
The package has no folder in `NeoConf`, and the build generates only the usual data headers for it.

| I want to change ... | Place |
|---|---|
| Which data are built | System constants, then a new build |
| Which data the vehicle offers to a scan tool | Configuration of the diagnosis |
| The value itself | The package that calculates it |

The last line is important. This package mainly passes values on, so follow a strange value back to its source.

##### Interfaces in and out
- **In**: quantities of the dosing system from `NeoDnoxCtl`.
- **In**: values of the urea sensors from `NeoSCRDev`.
- **In**: states from the software of the project.
- **Out**: data for the diagnostic services of `NeoDiaBas` and `NeoDiaApl`.
- **Out**: a status value for `NeoDnoxCtl`.

##### Scheduling
The data folders run in a fast task, close to the functions that deliver the values. The support functions run in slow
tasks. A diagnostic service itself has no fixed time. It reads the last value when a scan tool asks.

##### AUTOSAR mapping
In AUTOSAR the diagnostic communication manager (`Dcm`) answers the requests of a scan tool. An application component
provides the value of a parameter identifier (SWS_DiagnosticCommunicationManager 7.5.3). The package plays this role
of the application component.

##### Related topics
- [NeoDnoxCtl](01_NeoDnoxCtl.md): the control of the dosing system
- [NeoSCRCat](11_NeoSCRCat.md): the catalyst
- [Diagnostic communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): services and
  identifiers
- [Diagnostic stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md): `Dcm` and `Dem` as a
  standard

#### 4. Elsewhere
The separation between "calculate a value" and "show a value" is a general rule of software design.

### Summary Section
<!-- Written by me, from memory, after practising. -->
