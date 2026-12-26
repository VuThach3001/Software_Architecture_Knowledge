---
id: atlas-customer-shared-software-n-04-neoswsebcust
title: "NeoSwSEBCust — a third-party component as source code"
kind: package
packages: [NeoSwSEBCust, Rte, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1" }
    - { release: R19-11, document: TR_Methodology, section: "3.4.2.12" }
  code:
    - { package: NeoSwSEBCust, path: "NeoSwSEBCust" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSwSEBCust — a third-party component as source code

### Cue Column
- Why does a third company appear between customer and supplier?
- What does source code allow that object code does not?
- Which file of the package does the RTE generator read?

### Notes Section

#### 1. Essence
In general, a vehicle manufacturer can order a function from a software company and give it to the suppliers of its ECUs. The supplier then
integrates code that it did not write. A component description makes this possible: the RTE generator needs only the description to write the
header against which the code is compiled (SWS_RTE 3.1.1).
General topic: [Software components and VFB](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSwSEBCust` holds software of a third-party supplier for the customer. It is present as **source code** with an AUTOSAR component description.
The project compiles it with its own compiler and options.

What the functions do is project information and is not described here.

##### Position
Cluster *Customer Shared Software*, layer: customer.

```mermaid
flowchart LR
    P["NeoSwSEBCust"] -->|"component<br/>description"| G["RTE generator"]
    P -->|"values"| K["Configuration<br/>process"]
    G -->|"component header"| C["Compiler of<br/>the project"]
    P -->|"C code"| C
    K -->|"generated files"| C
    C --> E["Image of<br/>the ECU"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class P lib
    class G,K,C os
    class E app
```
*The package gives three kinds of input to the build: a description, configuration values and C code.*

##### Folder tree
There is one module folder with all files. A flat folder is practical for foreign code: the next delivery can replace it completely.

##### Files by role
| Kind of file | Role | Read by |
|---|---|---|
| C files and headers | The component | Compiler |
| Configuration files `*_Cfg.c`, `*_Cfg.h` | Settings that are fixed when the code is compiled | Compiler |
| Interface descriptions (ARXML) | Ports, runnables and data types | RTE generator |
| Configuration values (ARXML) | Values for modules of the basic software | Configuration process |

Who may change which file is a matter of the contract. In general practice delivered code is changed only by the one who delivers it, and the
integrator changes only what the delivery foresees for the project.

##### Configuration and generated output
The configuration values in the package go through the normal [configuration process](../../../03_Configuration-Process/README.md), like the values in
`NeoConf`. For the component the build also generates two headers: the component header from the RTE generator, and the memory-map header, which puts code
and data into the right sections.

##### Interfaces in and out
- **To the rest of the software**: ports. The code includes the component header of the RTE.
- **Inside**: private headers. Nobody outside should include them.

So start a search for a missing value at the ports of the component and at their connections, not in the C code.

##### Scheduling
The component description says when a runnable starts. The integrator maps its events to tasks of the project, see
[RTE and legacy processes](../../../10_RTE-and-Legacy-Processes/README.md). Rasters are project information.

##### AUTOSAR mapping
The package follows the AUTOSAR way more closely than the library in [NeoSwSCust](07_NeoSwSCust.md): it has ports, runnables and a component description. The methodology also knows the
delivery of a component as object code (TR_Methodology 3.4.2.12). With source code the project keeps the choice of compiler options and memory sections.

##### Related topics
- The common mechanism and the table of owners: [README of this cluster](../README.md)
- [Code generation](../../../05_Code-Generation/README.md): what the RTE generator makes from a component description
- [Integration recipes](../../../15_Integration-Recipes/README.md): how to add a component

#### 4. Elsewhere
No product is named here, because no public source was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->
