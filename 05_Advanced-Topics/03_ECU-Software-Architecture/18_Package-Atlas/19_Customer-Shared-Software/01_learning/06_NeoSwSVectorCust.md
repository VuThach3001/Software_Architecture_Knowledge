---
id: atlas-customer-shared-software-n-06-neoswsvectorcust
title: "NeoSwSVectorCust — third-party modules with their configuration"
kind: package
packages: [NeoSwSVectorCust, Rte, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1" }
    - { release: R19-11, document: TR_Methodology, section: "3.4.2.12" }
  code:
    - { package: NeoSwSVectorCust, path: "NeoSwSVectorCust" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSwSVectorCust — third-party modules with their configuration

### Cue Column
- Where is the configuration of these modules?
- Why does a search in `_neoout` not find it?
- What must fit when a foreign module meets the own basic software?

### Notes Section

#### 1. Essence
A module from another company often comes from another tool chain. Its configuration is then made with the tool of that company, and the result is a set of C
files. The module can still have a component description, so the RTE generator can connect it like every other component (SWS_RTE 3.1.1).
General topic: [Software components and VFB](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSwSVectorCust` holds modules of a third-party supplier for the customer. They are present as source code **together with their configuration**. The build
of the project compiles these files and does not generate them.

What the functions do is project information and is not described here.

##### Position
Cluster *Customer Shared Software*, layer: customer.

```mermaid
flowchart LR
    subgraph P["NeoSwSVectorCust"]
        CF["Configuration<br/>files"] --> M["Module code"]
        D["Component<br/>description"]
    end
    D --> G["RTE generator"]
    G --> R["Rte"]
    R <--> M
    M <--> B["Basic software of<br/>the ECU supplier"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class CF,M,D lib
    class G os
    class R app
    class B svc
```
*The configuration files lie in the package beside the code. The build does not write them.*

##### Folder tree
There is one folder for each module. Code, configuration and description of a module are together in this folder.

##### Files by role
| Kind of file | Role | Open it for |
|---|---|---|
| `<Module>.c`, `<Module>.h` | Source code | The function itself |
| `<Module>_Cfg.c`, `<Module>_Cfg.h` and similar | Finished configuration | A setting of the module |
| Small headers | Connection to the surrounding software | A name or type that does not fit |
| `<Module>_swc.arxml` | Description for the RTE generator | Ports and runnables |

##### Configuration and generated output
Here the direction is unusual. For own modules the values are in `NeoConf`, and the generated C files are in `_neoout`. For these modules the finished configuration
files are in the package. In general practice nobody edits such files by hand: the setting is changed in the tool, and the files are generated again. The project adds only
its own part, such as the memory-map headers, under `NeoConf`.

| | Own module | Module in this package |
|---|---|---|
| Values | `NeoConf` | In the tool that made the files |
| Configuration files in C | `_neoout` | In the package |
| Written by | The build of the project | A tool outside of this build |

##### Interfaces in and out
- **To the RTE**: ports in the component description.
- **To the basic software**: calls of standard interfaces.
- **To the ECU supplier**: an adapter closes the gaps between both worlds.

> [!WARNING]
> Both sides use the same name for a standard interface, but they can come from different AUTOSAR releases. Compare types and return values before you connect them.

##### Scheduling
The component description says when a runnable starts. The integrator maps its events to tasks of the project, see
[RTE and legacy processes](../../../10_RTE-and-Legacy-Processes/README.md). Rasters are project information.

##### AUTOSAR mapping
The names `_Cfg` and `_swc` follow common AUTOSAR habits, see [BSW general](../../../../../02_Software/19_AUTOSAR/05_BSW-General/README.md). The methodology also describes a component that is delivered as object code
(TR_Methodology 3.4.2.12). This package holds source code.

##### Related topics
- The common mechanism and the table of owners: [README of this cluster](../README.md)
- [Code generation](../../../05_Code-Generation/README.md): what the RTE generator makes from a component description
- [Integration recipes](../../../15_Integration-Recipes/README.md): how to add a component

#### 4. Elsewhere
No product is named here, because no public source was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->
