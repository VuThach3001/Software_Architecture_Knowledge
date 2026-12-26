---
id: atlas-customer-shared-software-n-05-neoswsitkcust
title: "NeoSwSITKCust — third-party source code with an AUTOSAR adapter"
kind: package
packages: [NeoSwSITKCust, Rte, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1" }
    - { release: R19-11, document: TR_Methodology, section: "3.4.2.12" }
  code:
    - { package: NeoSwSITKCust, path: "NeoSwSITKCust/NeoSwSITKCust_Generic" }
    - { package: NeoSwSITKCust, path: "NeoSwSITKCust/NeoSwSITKCust_Classic" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSwSITKCust — third-party source code with an AUTOSAR adapter

### Cue Column
- Why does the package have a generic and a classic folder?
- In which folder do I search for an RTE problem?
- Where do the differences of one ECU belong?

### Notes Section

#### 1. Essence
Software that is used in many ECUs should not depend on one of them. A common answer is to split it: the function itself in plain C, and a thin
**adapter** for each platform. For AUTOSAR Classic the adapter is a set of components with ports, which the RTE generator connects (SWS_RTE 3.1.1).
General topic: [Software components and VFB](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSwSITKCust` holds software of a third-party supplier for the customer. It is present as source code, together with an adapter for AUTOSAR Classic.

What the functions do is project information and is not described here.

##### Position
Cluster *Customer Shared Software*, layer: customer.

```mermaid
flowchart LR
    R["Rte"] <-->|"ports"| S["NeoSwSITKCust_Classic:<br/>AUTOSAR adapter"]
    S <--> C["NeoSwSITKCust_Generic:<br/>source code"]
    S -->|"component<br/>descriptions"| G["RTE generator"]
    G -->|"component<br/>headers"| S
    S -->|"values"| K["Configuration<br/>process"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class R app
    class S,G,K os
    class C lib
```
*Only the adapter knows the RTE. The generic part is reached through the adapter.*

##### Folder tree
| Module folder | Role | Open it for |
|---|---|---|
| `NeoSwSITKCust_Generic` | Source code that does not use the RTE | The function itself |
| `NeoSwSITKCust_Classic` | Adapter: components for AUTOSAR Classic, and the connection to this ECU | Ports, runnables, configuration values |

##### Files by role
| Kind of file | Folder | Role |
|---|---|---|
| `*_swc.arxml` | Classic | Description of a component: ports and runnables |
| C files with headers | Classic | Runnables of the components, and functions of this ECU that the software expects |
| Configuration values (ARXML) | Classic | Values for modules of the basic software |
| C files with headers | Generic | The software itself |

How the generic part works inside is not a topic of this page.

##### Configuration and generated output
The configuration values in the classic folder go through the normal [configuration process](../../../03_Configuration-Process/README.md). The RTE generator writes one
header for each component. The settings of the generic part are in a header in its own folder, so they are fixed when the code is compiled.

##### Interfaces in and out
- **To the RTE**: the ports of the components in the classic folder.
- **Between the folders**: function calls. The generic part has no port and includes no RTE header.
- **To this ECU**: the adapter. In general practice the differences of one ECU belong here and never into the generic part, because the next delivery replaces it.

This gives a simple order for a search. If a value does not arrive, look at the ports and their connections first, then at the runnable in the classic folder, and only
then at the generic part. A message of the RTE generator about this package leads to the classic folder.

##### Scheduling
The component description says when a runnable starts. The integrator maps its events to tasks of the project, see
[RTE and legacy processes](../../../10_RTE-and-Legacy-Processes/README.md). Rasters are project information.

##### AUTOSAR mapping
The components in the classic folder are normal AUTOSAR software components. The generic folder has no counterpart in AUTOSAR: for the standard it is the inside of a component. Such a component can also be delivered as object code
(TR_Methodology 3.4.2.12).

##### Related topics
- The common mechanism and the table of owners: [README of this cluster](../README.md)
- [Code generation](../../../05_Code-Generation/README.md): what the RTE generator makes from a component description
- [Integration recipes](../../../15_Integration-Recipes/README.md): how to add a component

#### 4. Elsewhere
No product is named here, because no public source was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->
