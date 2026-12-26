---
id: atlas-customer-shared-software-n-01-neoswsacust
title: "NeoSwSACust — adapters to the shared software"
kind: package
packages: [NeoSwSACust, NeoSwSCust, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1" }
  code:
    - { package: NeoSwSACust, path: "NeoSwSACust" }
    - { package: NeoSwSACust, path: "NeoSwSACust/__NeoSwSACust" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSwSACust — adapters to the shared software

### Cue Column
- Why does a library need adapters?
- What is the difference between an adapter process and a linker alias?
- Which file of an adapter do I open for which question?
- Who owns this package?

### Notes Section

#### 1. Essence
Two companies seldom use the same names, units and data types. If one of them delivers finished functions, somebody has to translate
between both worlds. AUTOSAR solves this with ports and a header from the contract phase (SWS_RTE 3.1.1). Software without
ports needs **adapters**: small functions that copy a value from one name to the other. General topic: [Software components and VFB](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSwSACust` holds the adapters between the supplier's application software and the shared software of the customer. The main job of an adapter
is to translate a value, not to calculate something new. The customer's functions themselves are not here. They come with [NeoSwSCust](07_NeoSwSCust.md).

##### Position
Cluster *Customer Shared Software*, layer: customer. The package lies between the application domains and the library.

```mermaid
flowchart LR
    A["Application<br/>domains"] -->|"own names"| I["In adapter"]
    I -->|"library names"| L["Library in<br/>NeoSwSCust"]
    L -->|"library names"| O["Out adapter"]
    O -->|"own names"| A
    K["Linker header:<br/>two names, one address"] -.-> L
    K -.-> A
    C["System constants<br/>of the delivery"] -->|"#if"| I
    C -->|"#if"| O
    S["Schedule in<br/>NeoConf"] -->|"calls"| I
    S -->|"calls"| O
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class A app
    class L,C lib
    class I,O,K,S os
```
*Values go through an adapter in each direction. The constants of the delivery decide which adapters exist in a build.*

##### Folder tree
The package is wide and flat: many small module folders with nearly the same content.

| Group | Role |
|---|---|
| Domain adapters | One folder for each application package that exchanges values. The folder name is the package name with a suffix for the shared software. |
| Service adapters | Give the library access to services of the supplier, such as stored data |
| Common modules | Values that belong to no single domain, and constants for the whole package |
| `__NeoSwSACust` | Files for the whole package: common header, linker header, list for the data stage |

##### Files by role

| File in a module folder | Question that it answers |
|---|---|
| `*.c` | Which value is copied, and how is it converted? |
| `*_confdata.xml` | Which processes does the module require, and under which condition? |
| `*_neoparvar.xml` | Which variables does it read, write or define? |
| `*_pub.h`, `*_inf.h` (some modules) | What can other modules use? |

Most C files also check that the constants they use exist. A missing constant stops the compiler with an error message. So a connection does not
disappear silently when a new delivery changes the constants.

##### Configuration and generated output
The switches for the exchange values do not come from this package. They are system constants in the variable descriptions of [NeoSwSCust](07_NeoSwSCust.md).
A common module of this package adds a few constants of its own. A list file in `__NeoSwSACust` tells the data stage to read these files for its conditions. For each module the data stage then
writes a header `*_dat.h`, which the C file includes. The package also has a folder in `NeoConf`, for memory-map headers.

##### Interfaces in and out
There are two kinds of connection:

| | Adapter process | Linker alias |
|---|---|---|
| Place | C file of a module folder | Linker header in `__NeoSwSACust` |
| What happens | The value is copied in each cycle | Both names get the same address |
| Conversion | Possible | Not possible |
| Good for | Single values | Whole arrays that nobody has to copy |

##### Scheduling
An adapter has separate processes for each direction and raster, and often one for each value. The processes are in the common schedule file in `NeoConf/NeoOsShell`. An *In* adapter belongs before the
library function, an *Out* adapter after it. If this order is wrong, a value can be one cycle old.

##### AUTOSAR mapping
In a design with ports, the RTE and its connectors would do this job. The adapters are the counterpart for software with global names.

##### Related topics
- The common mechanism: [README of this cluster](../README.md)
- [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md): one signal followed through two adapters
- [Multicore and variants](../../../14_Multicore-and-Variants/README.md): how a constant acts in the build
- [Description formats](../../../04_Description-Formats/README.md): the XML files of a module

#### 4. Elsewhere
No product is named here, because no public source was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->
