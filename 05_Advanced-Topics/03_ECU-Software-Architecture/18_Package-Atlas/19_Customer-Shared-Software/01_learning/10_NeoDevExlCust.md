---
id: atlas-customer-shared-software-n-10-neodevexlcust
title: "NeoDevExlCust — connections between customer functions and services"
kind: package
packages: [NeoDevExlCust, NeoSwSACust, Rte, NeoConf]
sources:
  code:
    - { package: NeoDevExlCust, path: "NeoDevExlCust" }
    - { package: NeoDevExlCust, path: "NeoDevExlCust/__NeoDevExlCust" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDevExlCust — connections between customer functions and services

### Cue Column
- What does this package do that `NeoSwSACust` does not?
- Which two styles of connection stand side by side here?
- How do I decide where a new connection belongs?

### Notes Section

#### 1. Essence
A delivered function needs more than input values. It also has to report results to common services and to know the state of the ECU. A small connecting component does this, so neither the function nor the service has to change. In software design this
is called a **wrapper** or a bridge. General topic: [Software components and VFB](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDevExlCust` holds small components that connect functions of the customer with **services** of the supplier's software. The functions themselves are in other packages of this cluster. Which services are connected is project
information.

##### Position
Cluster *Customer Shared Software*, layer: customer.

```mermaid
flowchart LR
    F["Functions of<br/>the customer"] -->|"global values"| O["Connection in<br/>the older style"]
    C["Delivered AUTOSAR<br/>component"] <-->|"ports, through<br/>the RTE"| W["Connection as<br/>component"]
    O -->|"call"| S["Services of<br/>the supplier"]
    W -->|"call"| S
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class F,C lib
    class O,W os
    class S svc
```
*Both connections have the same task. They differ in the way they meet the delivered software.*

##### Folder tree

| Module folder | Role |
|---|---|
| One folder for the older style | Takes global values and passes them to a service |
| One folder for the AUTOSAR style | A component with ports for a delivered component |
| `__NeoDevExlCust` | Data for the whole package |

##### Files by role

| File | Older style | AUTOSAR style |
|---|---|---|
| C file | Processes, each inside an `#if` of system constants | Runnables with calls of the RTE |
| Description of the interface | `*_neoparvar.xml` and `*_confdata.xml` | `*_swc.arxml` |
| Generated header | `*_dat.h` from the data stage | Component header from the RTE generator |

##### Configuration and generated output
In the older style the system constants decide which parts exist, as in [NeoSwSACust](01_NeoSwSACust.md). In the AUTOSAR style the component description names the ports and events. System
constants can act there too: a variation point in the description selects between events.

##### Interfaces in and out
- **In**: values of the library, or ports of the delivered component.
- **Out**: calls of functions that the services offer, or a value at a port of the delivered component.

Compare it with the adapters:

| | Adapter in `NeoSwSACust` | Connection in `NeoDevExlCust` |
|---|---|---|
| Partner | A variable | A service |
| Typical action | Copy and convert | Call a function of the service |

When you add something new, ask what the other side is. A variable belongs into an adapter. A service call belongs here.

##### Scheduling
The processes of the older style are in the schedule in `NeoConf/NeoOsShell`. The runnables of the AUTOSAR style have a timing event in the component description.

##### AUTOSAR mapping
The AUTOSAR part is a software component. Its description uses the type for service components. The other part has no counterpart. In a design with ports only, both would be components with a client port to the service.

##### Related topics
- The common mechanism: [README of this cluster](../README.md)
- [RTE and legacy processes](../../../10_RTE-and-Legacy-Processes/README.md): both styles in one ECU
- [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md): where services sit in the application

#### 4. Elsewhere
No product is named here, because no public source was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->
