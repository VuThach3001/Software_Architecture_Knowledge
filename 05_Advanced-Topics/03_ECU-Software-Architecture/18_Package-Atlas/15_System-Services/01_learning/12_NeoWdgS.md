---
id: atlas-system-services-n-12-neowdgs
title: "NeoWdgS — watchdog manager and watchdog interface"
kind: package
packages: [NeoWdgS, NeoWdgSApl, NeoESM, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogManager, section: "1.1, 1.3, 1.4, 7.2" }
    - { release: R19-11, document: SWS_WatchdogInterface, section: "7.1" }
  code:
    - { package: NeoWdgS, path: "NeoWdgS/WdgM", symbols: [WdgM_CheckpointReached, WdgM_MainFunction] }
    - { package: NeoWdgS, path: "NeoWdgS/WdgIf" }
    - { package: NeoConf, path: "NeoConf/NeoWdgS/WdgM" }
    - { package: configuration_output, path: "_neoout/WdgM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/WdgIf_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoWdgS — watchdog manager and watchdog interface

### Cue Column
- What does the manager add to a hardware watchdog?
- Which module has static C code, and which one is generated?
- Where are the watchdog drivers?
- What is in `NeoWdgSApl` and not here?

### Notes Section

#### 1. Essence
A hardware watchdog resets the controller when software does not trigger it in time. That shows only that *something* still runs.
The Watchdog Manager (WdgM) therefore supervises the program itself: functions report **checkpoints**, and the manager compares
them with the configuration (SWS WdgM 1.1 and 1.3). The Watchdog Interface (WdgIf) passes the calls to one or more watchdog
drivers and adds no function of its own (SWS WdgIf 7.1). General topics:
[Watchdog Stack](../../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md) and
[Watchdog](../../../../../02_Software/03_Microcontrollers/05_Watchdog/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoWdgS` holds the two standard modules WdgM and WdgIf with their generators. It is a safety package. So this page shows only its
structure and gives no values.

##### Position
Cluster *System Services*, layer services. The watchdog drivers are below it, in the MCAL.

```mermaid
flowchart TB
  F["Supervised function"] -->|"checkpoint"| W["WdgM<br/>supervision"]
  APL["NeoWdgSApl<br/>generated reports"] -->|"checkpoint"| W
  W -->|"trigger condition"| I["WdgIf<br/>selection of the driver"]
  I --> D["Watchdog drivers<br/>in Mcal"]
  E["EcuM in NeoESM"] -->|"init"| W
  C["NeoWdgSApl<br/>common configuration"] -.->|"generation"| W
  C -.->|"generation"| I
  classDef srv fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef eca fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class W,E,APL,C srv
  class F app
  class I eca
  class D mcal
```
*Checkpoints come in from above, the trigger condition goes out at the bottom. `NeoWdgSApl` appears twice: once at run time, once
before the build.*

##### Folder tree
| Module folder | Role |
|---|---|
| `WdgM` | Manager: static C, templates, parameter definition, samples |
| `WdgIf` | Interface: header and templates; its C code is generated |

##### Files by role
- **Static C**: `WdgM.c` and `WdgM_Prv.c`, the mechanism of the manager.
- **Templates**: `.xpt` files for tables, headers and descriptions of both modules.
- **Checks**: `WdgM_Validator.chk` stops the build when the configuration is not consistent.
- **Forwarder**: `WdgM_DemForward.ext` can create the diagnostic event of the manager in the configuration of Dem.
- **Samples**: `WdgM_Bsw_User.c_tpl` shows how a basic software function reports; `WdgM_Cfg_SchM.h_tpl` is the sample for the lock.

##### Configuration and generated output
| Values | Where |
|---|---|
| Lock of the manager, as a header and a C file | `NeoConf/NeoWdgS/WdgM` |
| Common configuration for the complete stack | `NeoConf/NeoWdgS/neo_WdgSConfAdapt`. The module that reads it is in `NeoWdgSApl` |

| Generated in `_neoout` | Content |
|---|---|
| `WdgM_Cfg.c`, `WdgM_PBcfg.c` | Tables of the manager |
| `WdgIf_Cfg.c`, `WdgIf_PBcfg.c` | Code and tables of the interface |
| `WdgM_Cfg_SWCD.arxml` | Ports, so that components can report through the RTE |
| `WdgM_Cfg_BSWMD.arxml`, `WdgIf_Cfg_BSWMD.arxml` | Module descriptions |
| `WdgM_Report.txt` | The configuration as text |

> [!WARNING]
> Do not edit the values of WdgM alone. The manager, the interface and the drivers must fit together, so the common configuration
> is the place for a change. Such a change also needs the safety process of the project, not only a build.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Supervised functions | `WdgM_CheckpointReached` |
| In | EcuM | Initialisation |
| Out | `WdgIf` | Trigger condition and mode |
| Out | Watchdog drivers | Through `WdgIf` |
| Out | Fault management, RTE | Interfaces of the standard for an event and for the status of the supervision |

##### Scheduling
EcuM initialises the manager from the init list. `WdgM_MainFunction` is a cyclic function, and the RTE generator places it in its
tasks. The page gives no task and no period, because these are safety details.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Supervision functions (WdgM 1.3, 7.2) | `WdgM` |
| Watchdog handling (WdgM 1.4) | `WdgM` together with `WdgIf` |
| Access to the drivers (WdgIf 7.1) | `WdgIf` |
| Watchdog driver | not here: `Mcal` |

##### Related topics
- [Safety](../../../11_Basic-Software/13_Safety/README.md): supervision as a part of the safety concept
- [MCAL](../../../11_Basic-Software/10_MCAL/README.md): the drivers below
- [NeoWdgSApl](13_NeoWdgSApl.md): common configuration and generated reports

#### 4. Elsewhere
Many real-time systems without AUTOSAR use a small supervisor task: every other task sets a flag, and the hardware watchdog is
triggered only when all flags are set.

### Summary Section
<!-- Written by me, from memory, after practising. -->
