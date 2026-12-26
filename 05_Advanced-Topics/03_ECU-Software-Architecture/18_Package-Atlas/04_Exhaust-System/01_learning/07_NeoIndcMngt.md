---
id: atlas-exhaust-system-n-07-neoindcmngt
title: "NeoIndcMngt — inducement management"
kind: package
packages: [NeoIndcMngt]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3" }
  code:
    - { package: NeoIndcMngt, path: "NeoIndcMngt/__NeoIndcMngt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoIndcMngt — inducement management

### Cue Column
- What does inducement mean?
- Why does the law need such a function?
- Which legal texts are the background?
- What does this page leave out on purpose?

### Notes Section

#### 1. Essence
**Inducement** means that a vehicle motivates its user to keep the emission control working. The word comes from
emission law. An SCR system needs a second liquid, and the engine runs just as well without it. The user would not
notice that the NOx is no longer reduced. So the law asks the manufacturer to inform the user and to make sure that
the liquid is used.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoIndcMngt` is the package for **inducement management**. It prepares status information for the inducement that
emission law requires. The law is public, so the purpose can be read there:

| Text | What it says |
|---|---|
| Regulation (EU) No 582/2011, Annex XIII | Heavy-duty vehicles need a driver warning system and a driver inducement system |
| Regulation (EU) 2024/1257 ("Euro 7"), Article 3 | Defines a low-reagent driver warning system |
| The same regulation, Article 4 | Vehicles have to be equipped with it |

The rules differ between markets and vehicle classes, and they change with the years. A project therefore follows the
text that is valid for its own market.

This repository is public. The page names the purpose, the place in the architecture and the links. It does not
describe what the package looks at, and it says nothing about a reaction of the vehicle.

##### Position
Cluster *Exhaust System*, layer: application. The diagram shows the chain in general, from the law to the user. It
does not show the inside of the package.

```mermaid
flowchart LR
    LAW["Emission law"] --> MFR["Manufacturer:<br/>builds the function in"]
    MFR --> SW["NeoIndcMngt:<br/>inducement management"]
    SW --> VEH["Other functions<br/>of the vehicle"]
    VEH -->|"information"| USR["User"]
    USR -->|"refills, repairs"| AIR["Emission control<br/>keeps working"]
    classDef law fill:#e6d9ff,color:#302448
    classDef app fill:#cfe8ff,color:#152f43
    classDef neu fill:#e0e0e0,color:#222222
    class LAW law
    class SW,VEH app
    class MFR,USR,AIR neu
```
*The software is only one link of the chain. The aim is an action of the user.*

##### Folder tree
The layout is the usual one of an application package. The folder `__NeoIndcMngt` holds the shared data. This page
does not list the other content.

##### Files by role
The files have the same roles as in every application package. The [common
form](../README.md#how-these-packages-are-built) describes them. There is no special kind of file.

##### Configuration and generated output
The package has no folder in `NeoConf`, and the build generates only the usual data headers for it. As in the other
packages of the cluster, system constants belong to the build and values belong to the calibration data.

##### Interfaces in and out
The single inputs and outputs are not described here. These topics explain the mechanisms that any function of this
kind builds on:

- [Fault management](../../../11_Basic-Software/09_Fault-Management/README.md): how a result of a check is stored and
  offered to other functions.
- [Communication services](../../../11_Basic-Software/04_Com-Services/README.md): how information reaches another ECU.

##### Scheduling
The package uses the normal process concept of the application software, with processes for the initialisation and
periodic ones. The page gives no details. How processes come into tasks is explained in [OS and
scheduling](../../../09_OS-and-Scheduling/README.md).

##### AUTOSAR mapping
AUTOSAR does not define a function for inducement. The application interfaces for the engine (EXP_AIPowertrain 5.3) do
not mention one. The reason is simple: the content comes from the law of a market, and a standard for software
architecture cannot fix it. The status of faults has its standard counterpart in the diagnostic event manager (`Dem`).

##### Related topics
- [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md): legal background,
  with links to the texts
- [NeoEGTaDet](04_NeoEGTaDet.md): the other package of this cluster with a purpose from emission law
- [NeoSCRCtl](12_NeoSCRCtl.md): diagnostic data of the SCR system
- [Automotive concepts](../../../../02_Automotive_Concepts/README.md): basics of emission laws

#### 4. Elsewhere
Outside of emission control the reminder for the seat belt follows a similar idea: a vehicle that works normally asks
its user to do something.

### Summary Section
<!-- Written by me, from memory, after practising. -->
