---
id: atlas-system-services-n-08-neoesm
title: "NeoESM — the ECU state manager"
kind: package
packages: [NeoESM, NeoSysB, NeoBSMM, NeoOs, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.1, 7.3.2, 7.3.3, 7.4, 7.6.2" }
  code:
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_Startup.c", symbols: [EcuM_Init, EcuM_StartupTwo] }
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_MainFunction.c", symbols: [EcuM_MainFunction] }
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_Shutdown.c" }
    - { package: NeoConf, path: "NeoConf/NeoESM/EcuM/EcuM_Common_EcucValues.arxml" }
    - { package: NeoConf, path: "NeoConf/NeoESM/EcuM/EcuM_Callout_Stubs.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoESM — the ECU state manager

### Cue Column
- Who starts the operating system?
- Which generated file shows the order of the driver initialisation?
- Which decisions about "stay awake" are not made here?
- Where does the project add its own code to start and shutdown?

### Notes Section

#### 1. Essence
The ECU State Manager (EcuM) brings the ECU from reset to normal operation and back to power-off. It initialises the first
drivers, starts the OS (SWS EcuM 7.3.2) and continues with the rest after the OS is running (7.3.3). At the end it controls the
shutdown (7.4), and it handles wakeup events (7.6). General topic:
[Mode Management](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoESM` holds the module EcuM with its generator. Its most visible product is the **init list**: the generated file that calls
the initialisation of each driver and module in a fixed order.

##### Position
Cluster *System Services*, layer services. EcuM works closely with the OS and with the system control in `NeoSysB`.

```mermaid
flowchart TB
  BOOT["Start code<br/>after reset"] --> E["EcuM in NeoESM"]
  E -->|"init list"| DRV["Drivers, memory,<br/>communication"]
  E -->|"StartOS"| OS["NeoOs"]
  OS -->|"StartupHook"| E
  E -->|"init"| B["BswM in NeoBSMM"]
  SYC["NeoSysB<br/>system control"] -->|"start of the shutdown"| E
  E -->|"last steps"| SYC
  classDef srv fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef oth fill:#e0e0e0,color:#222222
  class E,B srv
  class DRV,SYC cdd
  class BOOT,OS oth
```
*EcuM runs before the OS, is called again from the OS, and acts once more at the end. `NeoSysB` decides when the end begins.*

##### Folder tree
| Module folder | Role |
|---|---|
| `EcuM` | The module: static C, generator, parameter definition, samples for project files |
| `__NeoESM` | Package level: metadata |

##### Files by role
- **Static C**, one file per subject: `EcuM_Startup.c`, `EcuM_Shutdown.c`, `EcuM_Sleep.c`, `EcuM_WakeupServices.c`,
  `EcuM_MainFunction.c`, and small files for requests such as `EcuM_RequestRUN.c`.
- **Templates** (`.xpt`): one per generated file, with checks (`.chk`) and workflows (`.mwe`).
- **Samples**: `EcuM_Callout_Stubs.c_tpl` and others. The project copies and fills them.

##### Configuration and generated output
| Values | Where |
|---|---|
| Init list, wakeup sources, users, default shutdown target | `NeoConf/NeoESM/EcuM/EcuM_Common_EcucValues.arxml` |
| Project code for start and shutdown | `EcuM_Callout_Stubs.c` in the same folder |
| Lock and compiler settings | `EcuM_Cfg_SchM.h`, `EcuM_CompilerSpecific.h` |

| Generated in `_neoout` | Content |
|---|---|
| `EcuM_Cfg_Startup.c` | Init lists, per core |
| `EcuM_Cfg_Shutdown.c` | Calls of the last phase |
| `EcuM_Cfg_SynchPoint.c` | Points at which the cores wait for each other |
| `EcuM_Cfg_Sleep.c` | Functions for the sleep phase, as far as a project configures one |
| `EcuM_PBcfg.c` | Configuration set, chosen at the start |
| `EcuM_WarningReport.txt` | Findings of the generator |

> [!TIP]
> To answer "is my driver initialised before module X?", read `EcuM_Cfg_Startup.c`. It is generated C code, but short lines and
> plain calls make it easy to read. To change the order, edit the configuration and not this file.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Start code | `EcuM_Init` on every core |
| In | OS | `EcuM_StartupTwo` from the StartupHook |
| In | Users | Standard requests, for example for RUN. In this package set, `neo_SyC_States` in `NeoSysB` collects the reasons to stay on |
| In | Drivers | Notification of a wakeup event |
| Out | Drivers and modules | Their init functions |
| Out | OS | `StartOS` |
| Out | `BswM`, scheduler part of the RTE | Their initialisation; state of a wakeup source for `BswM` |

##### Scheduling
The init list runs before the OS exists, so no task and no lock of the OS is available there. Later, `EcuM_MainFunction` runs in a
cyclic task on every core. At the end the shutdown code runs on one core.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Start before the OS (7.3.2) | `EcuM_Init` and the generated init lists |
| Start after the OS (7.3.3) | `EcuM_StartupTwo` |
| Shutdown (7.4) | `EcuM_Shutdown.c`, generated calls and callouts |
| Wakeup source states (7.6.2) | `EcuM_WakeupServices.c` |
| Reasons to stay on, main relay, terminal 15 | not EcuM: `NeoSysB` |

##### Related topics
- [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md): the complete way from reset to power-off
- [Mode Management](../../../11_Basic-Software/01_Mode-Management/README.md): EcuM and BswM together
- [NeoSysB](11_NeoSysB.md) and [NeoOs](07_NeoOs.md)

#### 4. Elsewhere
A small microcontroller project has the same task in its `main()` function: initialise the clock and drivers, then start the
scheduler.

### Summary Section
<!-- Written by me, from memory, after practising. -->
