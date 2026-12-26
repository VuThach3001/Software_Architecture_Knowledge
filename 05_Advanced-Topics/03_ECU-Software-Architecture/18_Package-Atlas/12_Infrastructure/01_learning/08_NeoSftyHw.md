---
id: atlas-infrastructure-n-08-neosftyhw
title: "NeoSftyHw — safety mechanisms close to the hardware"
kind: package
packages: [NeoSftyHw, NeoConf, NeoMo, NeoPartnMgr, NeoESM, configuration_output]
sources:
  spec:
    - { release: R19-11, document: EXP_FunctionalSafetyMeasures, section: "2.3, 4.1, 4.2" }
    - { release: R19-11, document: SWS_OS, section: "8.4.4" }
  code:
    - { package: NeoSftyHw, path: "NeoSftyHw" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_InstLyr" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_MpuCntxtWrpr" }
    - { package: NeoConf, path: "NeoConf/NeoSftyHw" }
    - { package: NeoMo, path: "NeoMo/NeoMoExe_Co" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSftyHw — safety mechanisms close to the hardware

### Cue Column
- Which groups of modules does the package have?
- What do the endings `Cen`, `Partn`, `Diag` and `CfgGenr` mean?
- Why does the start-up code call functions with a strange long ending?
- Who calls the cyclic parts of this package?
- Where does this package end and where do `NeoMo` and `NeoWdgS` begin?

### Notes Section

#### 1. Essence
A safety function is only as good as the controller that computes it. So a safety concept also checks the
controller: its memory, its converters, its timers, the order of its program steps, and the way to switch
an output off. General topic:
[Standards and Certifications](../../../../../02_Software/09_Testing/04_Standards-and-Certifications/README.md).

> [!NOTE]
> This page shows structure only. Limits, times, coverage and reactions are safety details of a product and
> are left out on purpose.

#### 2. In the Reference Package

##### Purpose
`NeoSftyHw` contains the safety mechanisms that work close to the hardware. It does not judge the engine.
It gives a basis for the software that does: the function monitoring in `NeoMo` can only be trusted on a
controller that is in order.

##### Position
Cluster *Infrastructure*, layer: services. The package works beside the normal layers.

```mermaid
flowchart TB
  E["Start-up code<br/>and EcuM list"] --> S["NeoSftyHw"]
  X["Dispatcher generated<br/>by NeoMo"] --> S
  S --> M["MCAL and<br/>hardware units"]
  S --> Q["Queues of<br/>NeoPartnMgr"]
  S --> D["Fault management"]
  S -->|"trusted calls"| O["Operating system"]
  classDef own fill:#d9f2d9,color:#193c2c
  classDef svc fill:#e6d9ff,color:#302448
  classDef mc fill:#ffd6d6,color:#512321
  classDef os fill:#e0e0e0,color:#222222
  class S own
  class E,X,Q,D svc
  class M mc
  class O os
```
*Two groups of callers on top: one for the start, one for the cyclic work. The package itself has no task.*

##### Folder tree
All module folders have the prefix `neof_NeoSftyHw_`. They form seven groups:

| Group | Folder names after the prefix | Subject |
|---|---|---|
| Hardware tests | `AdcTest…`, `GtmTest…`, `MemTest…`, `HwLogicTest`, `CfgChk` | Converter, timer, memories, logic, settings |
| Error handling | `ErrHndlg…`, `ErrMngtModl…` | From a finding to a common reaction |
| Program flow | `ProgFlow…`, `RtePortMpg` | Order of the safety processes |
| Shut-off paths | `ShtOffPah…` | Test of the way to switch outputs off |
| Data and memory protection | `MpuCntxtWrpr`, `CplHndlg` | Calls across partitions, doubly stored values |
| External watchdog | `ExtWdg` | Second unit outside the controller |
| Common parts | `InstLyr`, `Ladp` | Instances per partition, adapter for older interfaces |

Four endings repeat in several groups:

| Ending | Meaning |
|---|---|
| `Cen` | Central part, once per controller |
| `Partn` | Part for one partition; gives the result to local software |
| `Diag` | Reports a result to fault management |
| `CfgGenr` | Generates tables from the configuration |

With this pattern you can guess a folder. The report of the converter test to fault management must be in
`AdcTestDiag`.

##### Files by role
- **Static C:** the mechanisms. A project does not change these files.
- **Generators:** Java with FreeMarker templates and a `.neobam` manifest, in about half of the folders.
- **Timer programs:** `.mcs` files in `GtmTestCen`. They run on the small processors inside the timer module.
- **Descriptions:** BSW module descriptions, and component descriptions where the RTE needs a port.

##### Configuration and generated output
| Place | Content |
|---|---|
| `NeoConf/NeoSftyHw/<module>` | Values as ARXML, or configuration as C code |
| `_neoout/neof_NeoSftyHw_…` | Generated tables, headers, descriptions and reports |
| `_neoout/neof_NeoSftyHw_MpuCntxtWrpr_…` | One wrapper file per wrapped function, and a report |

Two generators do more than fill tables:

- **Instance layer** (`InstLyr`): creates the data of each task and partition, for example queues. It reads
  the OS configuration and the process list of `NeoMo`.
- **Context wrapper** (`MpuCntxtWrpr`): generates a function around another function, so that the call
  runs with the rights of the right OS-Application. This explains the long function names in the generated
  start-up code of the EcuM.

##### Interfaces in and out
- **In:** calls from the start-up code and the EcuM list, cyclic calls from the dispatcher, wrapped calls from other packages.
- **Out:** drivers of the MCAL, queues of [NeoPartnMgr](06_NeoPartnMgr.md), events for fault management,
  trusted function calls to the OS.

##### Scheduling
The cyclic parts are not entered in the general schedule one by one. The generator `NeoMoExe_Co` of `NeoMo`
writes a dispatcher that calls them in a fixed order. To add a safety process, change that configuration.
Tasks and periods are left out here.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Core Test, RAM Test (EXP_FunctionalSafetyMeasures 4.1, 4.2) | Same goal, own modules |
| Logical supervision (EXP_FunctionalSafetyMeasures 2.3) | Same idea, own modules `ProgFlow…` |
| `CallTrustedFunction` (SWS_OS 8.4.4) | Used by the context wrapper |
| Watchdog Manager | Not here, but in `NeoWdgS` ([cluster 15](../../15_System-Services/README.md)) |

Two neighbours are easy to mix up. `NeoMo` checks what the **function** does, for example a torque.
`NeoWdgS` holds the AUTOSAR watchdog modules. `NeoSftyHw` checks the **controller**.

##### Related topics
- [Safety](../../../11_Basic-Software/13_Safety/README.md): the mechanisms in general
- [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md): the steps of a start
- [Multicore and Variants](../../../14_Multicore-and-Variants/README.md): partitions

#### 4. Elsewhere
Chip vendors offer self-test libraries for their controllers. One example is
[X-CUBE-CLASSB](https://www.st.com/en/embedded-software/x-cube-classb.html) from ST, with tests of the core,
RAM, flash and clock. Such a library covers only a part of the test group of this package. The parts for partitions, program flow and shut-off paths depend on
the architecture of the ECU and stay the work of the integrator.

### Summary Section
<!-- Written by me, from memory, after practising. -->
