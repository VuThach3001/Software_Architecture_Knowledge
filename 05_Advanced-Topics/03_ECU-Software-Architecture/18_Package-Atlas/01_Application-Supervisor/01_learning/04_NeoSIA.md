---
id: atlas-application-supervisor-n-04-neosia
title: "NeoSIA — immobiliser and access protection"
kind: package
packages: [NeoSIA, NeoConf, NeoSecServices, NeoComDia, NeoComPtc]
sources:
  spec:
    - { release: R19-11, document: EXP_AIBodyAndComfort, section: "4.11" }
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.2.18" }
  code:
    - { package: NeoSIA, path: "NeoSIA" }
    - { package: NeoConf, path: "NeoConf/NeoSIA" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSIA — immobiliser and access protection

### Cue Column
- Which two subjects share this package?
- Why is the immobiliser an application package and not basic software?
- Which folder adapts the package to the project?
- Which part of the package has its own generator?
- Which topics are left out here, and why?

### Notes Section

#### 1. Essence
An **immobiliser** prevents a vehicle from being started without a valid permission. The control unit of the engine takes
part, because the engine cannot run without it. AUTOSAR lists an immobiliser among the application functions of the body
domain, where it is described as an anti-theft system that can prevent the start of the engine (EXP_AIBodyAndComfort 4.11).
General topic: [Embedded security](../../../../../02_Software/15_Embedded-Security/README.md).

#### 2. In the Reference Package

> [!NOTE]
> This page shows the place and the file structure only. The method, the partners, the states and the settings of a build
> are left out on purpose.

##### Purpose
The package holds two separate subjects:

1. The **immobiliser** part of the engine control unit.
2. **Access protection** for memory ranges, which other packages use before they serve a tool.

The second subject is easy to overlook, because most module names speak of the first.

##### Position
Cluster *Application Supervisor*, layer: application. The decision about an engine start is a vehicle function, so it does not
belong to the services. The package uses services for everything technical.

```mermaid
flowchart TB
    COM["Communication<br/>stack"] <--> ADP
    subgraph PKG["NeoSIA"]
        ADP["Adaptation"] <--> CORE["Core"]
        CORE <--> CIF["Crypto interface"]
        CORE --> REP["Fault reporting"]
        ACC["Access protection"]
    end
    CIF <--> SEC["Security services"]
    CORE <--> NV["Non-volatile<br/>memory"]
    REP --> DSM["Fault management"]
    TOOL["Diagnostic and<br/>measurement protocols"] --> ACC
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    class ADP,CORE,CIF,REP,ACC app
    class COM,SEC,NV,DSM,TOOL svc
```
*Two groups in one package: the immobiliser parts work together, the access protection stands beside them.*

##### Folder tree

| Module folder | Role |
|---|---|
| `NeoSIA_Core` | Central part of the immobiliser, with its handling of stored data |
| `NeoSIA_Adapt` | Adaptation to the project: bus, ports and services |
| `NeoSIA_CryptoIfc1` | Interface to the security functions |
| `NeoSIA_EMSIFC` | Interface to the engine management: reports faults |
| `NeoAccPr` | Access protection for memory ranges, with its generator |
| `NeoAccPrAppl` | A small function for other packages that ask the access protection |
| `__NeoSIA` | Common header and description of the whole package |

##### Files by role
- **Static C and headers** in every module. The code is written by hand.
- **Component descriptions** (`*_swcd.arxml`) for the core and the adaptation. A composition file connects their ports with
  the partners.
- **Configuration values** (`*_ecucvalues.arxml`, `*_confdata`) for basic software modules that the package uses.
- **Descriptions** (`*_neoparvar.xml`) in every module.
- **Generator** in `NeoAccPr`: a script, templates and a build-action manifest. So a part of the access protection exists only
  after a build.

##### Configuration and generated output

| Place | Content |
|---|---|
| `NeoConf/NeoSIA/NeoSIA_Adapt` | Project part of the immobiliser |
| `NeoConf/NeoSIA/NeoAccPr` | Project part of the access protection |
| `_neoout` | Generated files of the access protection |

This page does not describe the content of these files.

##### Interfaces in and out
- **In**: messages from the communication stack, requests from diagnosis, stored data.
- **Out**: faults for the fault management and data for storage.
- **Access protection**: a function interface for other packages. `NeoComDia` (diagnosis) and `NeoComPtc` (measurement and
  calibration) are examples of callers.

##### Scheduling
The immobiliser has initialisation steps and periodic steps. Some are processes of the older kind, others are RTE events of
the components. The access protection has no task: it runs when somebody calls it.

##### AUTOSAR mapping

| Part | AUTOSAR view |
|---|---|
| Core and adaptation | Described as *service components* with ports |
| Crypto interface | A user of the crypto stack, not a part of it |
| Access protection | Not a standard module. In the standard, Dcm compares a request with memory ranges in its own configuration (SWS_DiagnosticCommunicationManager 7.5.2.18). That covers diagnosis only |

##### Related topics
- [Security](../../../11_Basic-Software/14_Security/README.md): the principle of the immobiliser, roles and access levels
- [Diagnostic communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): who asks for memory
- [Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md): keys and jobs in general

#### 4. Elsewhere
General operating systems know the second subject too: memory has ranges, and each range has access rights. In Linux, the file
`/proc/<pid>/maps` lists the memory ranges of a program with their rights.

### Summary Section
<!-- Written by me, from memory, after practising. -->
