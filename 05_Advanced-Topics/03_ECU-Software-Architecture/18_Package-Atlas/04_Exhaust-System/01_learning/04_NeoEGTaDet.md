---
id: atlas-exhaust-system-n-04-neoegtadet
title: "NeoEGTaDet — tampering detection of the exhaust system"
kind: package
packages: [NeoEGTaDet]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3" }
  code:
    - { package: NeoEGTaDet, path: "NeoEGTaDet/__NeoEGTaDet" }
status: reviewed
---

# Cornell Notes

## Topic: NeoEGTaDet — tampering detection of the exhaust system

### Cue Column
- What does emission law call tampering?
- Why is a function in the ECU only one layer of protection?
- What does this page leave out on purpose?
- Which topics help to understand such a package?

### Notes Section

#### 1. Essence
**Tampering** means that somebody switches off or changes a system of a vehicle, so that the vehicle no longer fulfils
the emission law. One changed vehicle can emit as much as many normal vehicles. Therefore the law does not only forbid
tampering. It also asks the manufacturers to protect their vehicles.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoEGTaDet` is the package for **tampering detection in the exhaust system**. The name is short for *exhaust-gas
tampering detection*. Its purpose comes from public law:

| Text | What it says |
|---|---|
| Regulation (EU) 2024/1257 ("Euro 7"), Article 3 | Defines the word tampering. The definition includes software and data |
| The same regulation, Article 4 | Manufacturers must keep weak points of a vehicle as small as possible |
| Regulation (EU) No 582/2011, Annex XIII | Rules for heavy-duty vehicles about the correct operation of the NOx control |

This repository is public. Details of a protection would mainly help those who want to avoid it. So this page stops at
the purpose, the place in the architecture and the links.

##### Position
Cluster *Exhaust System*, layer: application. The diagram shows the general layers of protection against tampering. It
does not show how the package works.

```mermaid
flowchart TB
    LAW["Emission law"] --> ACC["Access:<br/>who may change software?"]
    LAW --> INT["Integrity:<br/>is the software original?"]
    LAW --> COM["Communication:<br/>is the message real?"]
    LAW --> FUN["Function:<br/>NeoEGTaDet"]
    ACC --> VEH["Vehicle that keeps<br/>its emission control"]
    INT --> VEH
    COM --> VEH
    FUN --> VEH
    classDef law fill:#e6d9ff,color:#302448
    classDef svc fill:#d9f2d9,color:#193c2c
    classDef app fill:#cfe8ff,color:#152f43
    classDef neu fill:#e0e0e0,color:#222222
    class LAW law
    class ACC,INT,COM svc
    class FUN app
    class VEH neu
```
*Several independent layers work together. The package belongs to the layer of functions in the application software.*

##### Folder tree
The layout is the usual one of an application package. The folder `__NeoEGTaDet` holds what the package shares. This
page does not list the other content.

##### Files by role
The files have the same roles as in every application package. The [common
form](../README.md#how-these-packages-are-built) describes them. There is no special kind of file.

##### Configuration and generated output
The package has no folder in `NeoConf`, and the build generates only the usual data headers for it. As in the other
packages of the cluster, system constants belong to the build and values belong to the calibration data.

##### Interfaces in and out
The inputs and outputs are not described here. For the general mechanisms, read these topics:

- How does a function report a result? See [fault
  management](../../../11_Basic-Software/09_Fault-Management/README.md).
- How do ECUs trust a message? See [protected
  communication](../../../11_Basic-Software/07_Protected-Communication/README.md).
- How is software protected against changes? See [security](../../../11_Basic-Software/14_Security/README.md).

##### Scheduling
The package uses the normal process concept of the application software. The page gives no details. How processes come
into tasks is explained in [OS and scheduling](../../../09_OS-and-Scheduling/README.md).

##### AUTOSAR mapping
AUTOSAR does not define a function for tampering detection. The application interfaces for the engine
(EXP_AIPowertrain 5.3) do not mention one. AUTOSAR offers mechanisms for the other layers of the diagram: the crypto
stack for integrity, and secure onboard communication for messages. The fault management has its standard counterpart
in the diagnostic event manager (`Dem`).

##### Related topics
- [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md): legal background,
  with links to the texts
- [NeoIndcMngt](07_NeoIndcMngt.md): the other package of this cluster with a purpose from emission law
- [Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md): general mechanisms for integrity
- [Automotive concepts](../../../../02_Automotive_Concepts/README.md): basics of emission laws

#### 4. Elsewhere
Other devices have the same problem: an electricity meter, for example, is sealed, because a user could gain something
from a false value.

### Summary Section
<!-- Written by me, from memory, after practising. -->
