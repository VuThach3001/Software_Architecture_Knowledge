---
id: atlas-exhaust-system-n-08-neonsc
title: "NeoNSC — shared parts for a NOx storage catalyst"
kind: package
packages: [NeoNSC, NeoEGSDia, NeoComEOL]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3" }
  code:
    - { package: NeoNSC, path: "NeoNSC/__NeoNSC" }
    - { package: NeoNSC, path: "NeoNSC/__NeoNSCS" }
    - { package: NeoNSC, path: "NeoNSC/NeoNSCSrv_Lib" }
status: reviewed
---

# Cornell Notes

## Topic: NeoNSC — shared parts for a NOx storage catalyst

### Cue Column
- What does a NOx storage catalyst do?
- What do the files of this package contain?
- What is a service value?
- Where do I find the sensors, models and temperatures around such a catalyst?

### Notes Section

#### 1. Essence
A **NOx storage catalyst** first collects nitrogen oxides (NOx) while the exhaust contains much oxygen. In a short
second phase without free oxygen it turns them into nitrogen. It needs no second tank. It is one of the known ways to
reduce NOx, and SCR with urea is another one.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoNSC` contains **shared definitions and a service function for a NOx storage catalyst**. NSC is the short form of
*NOx storage catalyst*. The files show two things:

- common headers and descriptions, which give the subject one name for the whole software,
- a service function. It exchanges a value about the catalyst with a diagnostic tester.

A project chooses if a vehicle has such a catalyst. This page describes only what these files hold. For the way the
catalyst works, read the general topic.

##### Position
Cluster *Exhaust System*. The diagram shows the path of the service value.

```mermaid
flowchart LR
    TST["Diagnostic<br/>tester"] <-->|"service value"| DIA["NeoDiaBas:<br/>diagnostic services"]
    DIA <--> SRV["NeoNSC:<br/>service function"]
    SRV -->|"notice about<br/>a new value"| EOL["NeoComEOL:<br/>service coordination"]
    SRV -->|"status"| EGS["NeoEGSDia:<br/>diagnosis of the<br/>sensor signals"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cdd fill:#fff3b0,color:#4a3f10
    classDef neu fill:#e0e0e0,color:#222222
    class SRV,EGS app
    class DIA,EOL svc
    class TST neu
```
*The tester reads or writes one value, and the package passes the news on.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoNSCSrv_Lib` | Service function, with functions to read and to write the value |
| `__NeoNSCS` | Header of the service part, and the entry that connects it with the tester |
| `__NeoNSC` | Common header and description of the whole subject |

The names are close to each other. Remember the letter **S** at the end: it stands for *service*.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). One file is special: in
`__NeoNSCS` a `*_confdata.xml` file describes the service value. It names the two functions that the diagnosis calls,
and the data type. So the diagnostic package needs no own code for this value.

##### Configuration and generated output
The package has no folder in `NeoConf`, and the build generates only the usual data headers for it. The project part
of the software can also hold functions and values about such a catalyst. System constants decide what is built.

To change the entry for the tester, edit the `*_confdata.xml` file in `__NeoNSCS` and build again.

##### Interfaces in and out
- **In**: the service value from a tester, and the state of the ignition.
- **Out**: the notice about a new value for `NeoComEOL`, which coordinates such services.
- **Out**: a status value for `NeoEGSDia`.

Other values around the catalyst come from other packages:

| Value | Package |
|---|---|
| NOx and oxygen at a place in the exhaust line | `NeoEGSPrepn` |
| Temperature and flow of the exhaust gas | `NeoExhMod` |
| Control of the exhaust temperature | `NeoExhMgT` |

##### Scheduling
The service function has a process for the initialisation and one in a slow task. The functions that read and write
the value have no task of their own. The diagnosis calls them when a tester asks.

##### AUTOSAR mapping
In AUTOSAR a tester reads and writes such values through the diagnostic communication manager (`Dcm`). The
configuration connects a data element with two functions of an application component. The pattern of this package is
the same: one entry in the configuration, one function to read and one to write.

##### Related topics
- [NeoOxiCat](09_NeoOxiCat.md), [NeoPFlt](10_NeoPFlt.md) and [NeoSCRCat](11_NeoSCRCat.md): other packages with service
  values
- [NeoEGSPrepn](03_NeoEGSPrepn.md): the sensor values
- [Diagnostic communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): how a tester reaches a
  function

#### 4. Elsewhere
A service value is common wherever a part can be replaced and the software cannot see the new part by itself.

### Summary Section
<!-- Written by me, from memory, after practising. -->
