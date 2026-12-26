---
id: atlas-application-supervisor-n-02-neohesrv
title: "NeoHESrv — helpers for engines with several banks"
kind: package
packages: [NeoHESrv, NeoGConf, NeoSrvPT, NeoEpm]
sources:
  code:
    - { package: NeoHESrv, path: "NeoHESrv/NeoHESrv_Lib/neohesrv_lib.c" }
    - { package: NeoHESrv, path: "NeoHESrv/NeoHESrv_MacroDef" }
    - { package: NeoHESrv, path: "NeoHESrv/NeoHESrv_RCVnsync" }
    - { package: NeoHESrv, path: "NeoHESrv/__NeoHESrv" }
status: reviewed
---

# Cornell Notes

## Topic: NeoHESrv — helpers for engines with several banks

### Cue Column
- What is a bank, and why does it double the number of variables?
- How can one source text serve two banks?
- Which folder makes one value out of several?
- What changes when two control units share one engine?
- Where does a project choose the layout?

### Notes Section

#### 1. Essence
A **bank** is a group of cylinders that has its own air or exhaust path. A V engine often has two. Then many values exist
twice, for example two temperatures or two pressures, and the same calculation has to run for each. A very large engine
can even be shared by two control units. Copying the source for each bank would be easy to start and hard to maintain.
General topic: [Programming fundamentals](../../../../../02_Software/02_Programming-Fundamentals/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoHESrv` gives the application domains small helpers for such engines. It is not a set of general engine services, and it
has no control function of its own. It answers three questions:

1. How do I get **one value** from two banks or from all cylinders of a bank?
2. How do I write a function **once** and build it for each bank?
3. How do I read or write a signal that may be connected to the **other control unit**?

##### Position
Cluster *Application Supervisor*, layer: application. The helpers are used from several domains and depend on few others.

```mermaid
flowchart TB
    GC["NeoGConf:<br/>system constants<br/>for the layout"] -->|"select the form"| MAC
    GC --> LIB
    subgraph HES["NeoHESrv"]
        MAC["NeoHESrv_MacroDef:<br/>names per bank"]
        LIB["NeoHESrv_Lib:<br/>one value from several"]
        RCV["NeoHESrv_RCVnsync:<br/>values of the<br/>current bank"]
    end
    EPM["NeoEpm:<br/>current cylinder"] --> RCV
    SRV["NeoSrvPT:<br/>basic arithmetic"] --> LIB
    MAC --> DOM["Air, temperature,<br/>exhaust and other domains"]
    LIB --> DOM
    RCV --> DOM
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef cdd fill:#fff3b0,color:#4a3f10
    class MAC,LIB,RCV,DOM app
    class GC,SRV svc
    class EPM cdd
```
*Three independent helpers. The macros work while the code is compiled, the other two work at run time.*

##### Folder tree

| Module folder | Role |
|---|---|
| `NeoHESrv_Lib` | Functions that combine values: minimum, maximum, sum or average of two banks; minimum, maximum or average over the cylinders of one bank or of one control unit |
| `NeoHESrv_MacroDef` | Macros that add the bank to a name or leave it out on an engine with a single path, and macros for signals of the own or the other control unit |
| `NeoHESrv_RCVnsync` | A process that copies the values of the bank to which the current cylinder belongs into variables without a bank name |
| `__NeoHESrv` | The common header, which includes the others as the project needs them |

##### Files by role
- **Static C and headers**: written by hand in the library and in the macro module.
- **Model-generated C**: `NeoHESrv_RCVnsync` was generated from an ASCET model.
- **Descriptions**: each module has a `*_neoparvar.xml` with its functions, variables and calibration data.
- **Schedule wishes**: the `*_confdata.xml` files of the library and of the copy module name the processes that the project has
  to call, each with a condition.

##### Configuration and generated output
The package has no generator and no folder of its own in `NeoConf`. It is configured by two means:

- **System constants** in `NeoGConf` describe the layout: how many air and exhaust paths, one control unit or two. The
  preprocessor then keeps only the form that fits.
- **Calibration data** in the library describes which cylinder belongs to which bank and to which control unit.

This page does not say which layout a product uses.

##### Interfaces in and out
*In*: the current cylinder from the engine position package, and basic arithmetic from
`NeoSrvPT` in the cluster [AUTOSAR libraries](../../17_AUTOSAR-Libraries/README.md). *Out*: C functions and macros. There are no
AUTOSAR ports.

The macros need a special way of use. A function keeps the part that depends on the bank in an extra header, which includes the
macro header itself. The C file sets the bank number and includes the extra header, once for each bank. The macros are
defined again each time, so the same text becomes different variables:

```c
#define BANK 1
#include "demo_part.h"     /* TEMP(x) becomes x##_B1 */
#undef  BANK
#define BANK 2
#include "demo_part.h"     /* TEMP(x) becomes x##_B2 */
```

The names in this example are invented. So when you search for a variable that ends with a bank number and find no
assignment, search for the name without the ending.

##### Scheduling
Library functions and macros run in the task of their caller. Two parts can have an entry of their own in the schedule: the
copy process, which is meant for projects with two exhaust paths and needs the current cylinder, and an optional process of
the library for work that runs once per segment.

##### AUTOSAR mapping
AUTOSAR has no counterpart. In a design with components, one component type with **two instances**, one for each bank, would
solve the same problem. The RTE then keeps the data of the instances apart. See
[Software components](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md).

##### Related topics
- [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md): the supervisor cluster
- [Air system](../../../12_Application-Software/02_Air-System/README.md): values per bank in use
- [Multicore and variants](../../../14_Multicore-and-Variants/README.md): system constants

#### 4. Elsewhere
The Python interpreter CPython uses the same trick. `Objects/unicodeobject.c` includes the same search headers several times,
each time after a header that selects another character width. So one source text serves all widths.

| Way | Advantage | Limit |
|---|---|---|
| Header included once per variant, as here | No run-time cost, readable variable names | Hard to search and to debug |
| Array with the bank as index | Simple, one function | Names in the calibration tool need an index |
| C++ template or class instance | Checked by the compiler | Needs C++ |

### Summary Section
<!-- Written by me, from memory, after practising. -->
