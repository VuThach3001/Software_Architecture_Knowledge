---
id: atlas-system-services-n-13-neowdgsapl
title: "NeoWdgSApl — common configuration and generated reports for the watchdog stack"
kind: package
packages: [NeoWdgSApl, NeoWdgS, NeoOs, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogManager, section: "1.1, 7.2.1, 7.2.2" }
  code:
    - { package: NeoWdgSApl, path: "NeoWdgSApl/neo_WdgSConfAdapt" }
    - { package: NeoWdgSApl, path: "NeoWdgSApl/neo_WdgDeadline" }
    - { package: NeoWdgSApl, path: "NeoWdgSApl/neo_WdgAlv" }
    - { package: NeoConf, path: "NeoConf/NeoWdgS/neo_WdgSConfAdapt/neo_WdgSConfAdapt_EcucValues.arxml" }
    - { package: configuration_output, path: "_neoout/neo_WdgSConfAdapt_Report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoWdgSApl — common configuration and generated reports for the watchdog stack

### Cue Column
- Which module of this package has no code in the ECU at all?
- What does a "forwarder" write, and when does it run?
- Why is a report of a checkpoint generated and not written by hand?
- In which `NeoConf` folder is the input of this package?

### Notes Section

#### 1. Essence
The Watchdog Manager waits for **checkpoints** from the functions that it supervises (SWS WdgM 1.1). *Alive* supervision asks
whether something runs often enough (7.2.1). *Deadline* supervision asks how much time passes between two points (7.2.2).
Someone must call the manager at the right places, and the configuration of several modules must agree. General topic:
[Watchdog Stack](../../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoWdgSApl` supports the watchdog stack in `NeoWdgS` in two ways. Before the build, it turns one common configuration into the
configurations of all modules concerned. At run time, functions from its generators report checkpoints for tasks. It is a safety
package. So this page shows only the structure.

##### Position
Cluster *System Services*, around the watchdog stack.

```mermaid
flowchart LR
  IN["Common configuration<br/>in NeoConf"] --> AD["neo_WdgSConfAdapt<br/>forwarders"]
  AD -->|"values"| W["WdgM"]
  AD -->|"values"| I["WdgIf"]
  AD -->|"values"| D["Watchdog driver"]
  AD -->|"values"| AL["neo_WdgAlv"]
  AD -->|"values"| DL["neo_WdgDeadline"]
  AL -.->|"checkpoint"| W
  DL -.->|"checkpoint"| W
  classDef srv fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef eca fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  classDef oth fill:#e0e0e0,color:#222222
  class W srv
  class AD,AL,DL cdd
  class I eca
  class D mcal
  class IN oth
```
*Solid arrows happen before the build, dashed arrows at run time. One input reaches five modules.*

##### Folder tree
| Module folder | Role |
|---|---|
| `neo_WdgSConfAdapt` | Configuration adapter: one forwarder per target module, a check and a report. No code for the ECU |
| `neo_WdgAlv` | Generator for functions that serve alive supervision of tasks |
| `neo_WdgDeadline` | Generator for functions that serve deadline supervision of tasks |

##### Files by role
- **Forwarders** (`*_Forward.ext` with a workflow): read the common configuration and create the values of one other module.
- **Templates** (`.xpt`): C code, header and module description of `neo_WdgAlv` and `neo_WdgDeadline`.
- **Checks** (`*_Validator.chk`): find a wrong configuration before any code is generated.
- **Parameter definitions**: one own file per module, because AUTOSAR defines none of the three.
- **Headers**: one fixed header each for the two run-time modules. There is no static C file.
- **Samples**: for memory sections and for the entries in the RTE configuration.

A **forwarder** is a program of the configuration step. It does not call anything in the ECU.

##### Configuration and generated output
The input is one file: `neo_WdgSConfAdapt_EcucValues.arxml` in `NeoConf/NeoWdgS/neo_WdgSConfAdapt`.

> [!NOTE]
> The input is in the folder of `NeoWdgS`, although the module is in `NeoWdgSApl`. `NeoConf` has no folder `NeoWdgSApl`.

| Generated in `_neoout` | Content |
|---|---|
| `neo_WdgAlv_Cfg.c`, `.h` | Output of the generator for alive supervision |
| `neo_WdgDeadline_Cfg.c`, `.h` | Output of the generator for deadline supervision |
| `neo_WdgAlv_Cfg_BSWMD.arxml`, `neo_WdgDeadline_Cfg_BSWMD.arxml` | Descriptions, so that the functions can be scheduled |
| `neo_WdgSConfAdapt_Report.txt` and a report per run-time module | The result as text |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Project | The common configuration |
| Out, before the build | `WdgM`, `WdgIf`, watchdog driver | Their configuration values |
| Out, at run time | `WdgM` | Standard calls of the manager, above all `WdgM_CheckpointReached` |

##### Scheduling
`neo_WdgSConfAdapt` has no process. The functions of the other two modules are placed inside the tasks that they report for. The
page does not name these tasks and gives no times.

##### AUTOSAR mapping
| AUTOSAR | Relation |
|---|---|
| Alive supervision (WdgM 7.2.1) | `neo_WdgAlv` reports, `WdgM` evaluates |
| Deadline supervision (7.2.2) | `neo_WdgDeadline` reports, `WdgM` evaluates |
| Common configuration of the stack | No standard module: AUTOSAR configures each module separately |

##### Related topics
- [Safety](../../../11_Basic-Software/13_Safety/README.md)
- [Configuration Process](../../../03_Configuration-Process/README.md): the step in which forwarders run
- [NeoWdgS](12_NeoWdgS.md): the manager itself

#### 4. Elsewhere
Without such an adapter, an engineer configures the manager, the interface and the driver one by one and checks by hand that
the values agree.

### Summary Section
<!-- Written by me, from memory, after practising. -->
