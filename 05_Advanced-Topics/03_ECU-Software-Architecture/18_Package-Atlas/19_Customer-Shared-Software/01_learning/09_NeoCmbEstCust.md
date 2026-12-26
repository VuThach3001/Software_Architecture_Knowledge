---
id: atlas-customer-shared-software-n-09-neocmbestcust
title: "NeoCmbEstCust — functions for one customer in a separate package"
kind: package
packages: [NeoCmbEstCust, NeoCmbEst, NeoConf]
sources:
  code:
    - { package: NeoCmbEstCust, path: "NeoCmbEstCust" }
    - { package: NeoCmbEstCust, path: "NeoCmbEstCust/__NeoCmbEstCust" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCmbEstCust — functions for one customer in a separate package

### Cue Column
- Why is a customer variant a package of its own?
- Which form of delivery does this package show?
- How is it different from the library in `NeoSwSCust`?

### Notes Section

#### 1. Essence
A software platform serves many customers. Sometimes one of them needs functions that the others do not use. There are two ways: switches inside the common package, or a separate package. A separate package keeps the
common one clean and makes the ownership visible. General topic: [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCmbEstCust` holds application functions for one customer. They are kept as **source code** beside the platform package `NeoCmbEst`. What the functions calculate is project information.

##### Position
Cluster *Customer Shared Software*, layer: customer. In the build it behaves like a normal application package.

```mermaid
flowchart LR
    D["Input from other<br/>packages"] --> P["NeoCmbEstCust:<br/>source code"]
    P -->|"messages"| U["Other application<br/>packages"]
    X["Descriptions in<br/>the package"] --> DS["Data stage"]
    DS -->|"headers"| P
    S["Schedule in<br/>NeoConf"] -->|"calls"| P
    N["NeoCmbEst:<br/>platform package"] -.-|"package<br/>beside it"| P
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class D,U,N app
    class P,X lib
    class DS,S os
```
*No adapter is drawn, because the code already uses the names and formats of the supplier.*

##### Folder tree

| Group | Role |
|---|---|
| Function folders | One folder for each part of the functions |
| `__NeoCmbEstCust` and a second frame folder | Data for the whole package: common definitions and a list of processes |

##### Files by role

| File | Role |
|---|---|
| `*.c` | Function, generated from a model |
| `*_neoparvar.xml` | Variables, parameters and conversion rules |
| `*_confdata.xml` | Required processes and other needs |
| `*_mc.ulf` | Report of the tool that checked the model |

##### Configuration and generated output
The package needs no special path. The files go through the [configuration process](../../../03_Configuration-Process/README.md) and the data stage like those of every application package. The data stage writes the `*_dat.h` headers, and
a header with the message macros gives access to values of other packages.

##### Interfaces in and out
The package reads and writes **messages** of the supplier's software. No translation is needed
on this way. If the library needs a value from here, an adapter in [NeoSwSACust](01_NeoSwSACust.md) passes it on, as for every other application package. The main differences from the library:

| | `NeoCmbEstCust` | Library in `NeoSwSCust` |
|---|---|---|
| Form | Source code | Object code |
| Names | Names of the supplier | Names of the customer |
| Adapter to the supplier's software | No | Yes |
| Compiler options | Chosen by the project | Fixed at the delivery |
| Way to leave it out | The package, together with the places that read its messages | Switches of the delivery |

##### Scheduling
The functions have processes for the start-up and for normal operation. They are listed in the schedule file in `NeoConf/NeoOsShell`. Rasters are project information.

##### AUTOSAR mapping
The functions are not components with ports. They belong to the older kind of code with processes and messages, see [RTE and legacy processes](../../../10_RTE-and-Legacy-Processes/README.md).

##### Related topics
- The common mechanism: [README of this cluster](../README.md)
- [Combustion packages](../../03_Combustion-System/README.md): the platform package `NeoCmbEst`
- [Multicore and variants](../../../14_Multicore-and-Variants/README.md): other ways to build a variant

#### 4. Elsewhere
No product is named here, because no public source was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->
