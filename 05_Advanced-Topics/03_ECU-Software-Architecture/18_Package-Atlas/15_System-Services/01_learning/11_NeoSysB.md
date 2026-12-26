---
id: atlas-system-services-n-11-neosysb
title: "NeoSysB — system control, from terminal 15 to power-off"
kind: package
packages: [NeoSysB, NeoSysA, NeoESM, NeoOs, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.1, 7.4, 7.6.2" }
  code:
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_States/neo_SyC_States.c" }
    - { package: NeoSysB, path: "NeoSysB/neo_T15" }
    - { package: NeoSysB, path: "NeoSysB/neo_MRly" }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_Rtc" }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_ShutdownServices" }
    - { package: NeoConf, path: "NeoConf/NeoSysB/neo_SyC_States" }
    - { package: NeoConf, path: "NeoConf/NeoSysB/neo_T15" }
    - { package: configuration_output, path: "_neoout/neo_SyC_States_Report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSysB — system control, from terminal 15 to power-off

### Cue Column
- Which module holds the state machine of the ECU?
- How does a function keep the ECU awake after ignition off?
- Which module knows how long the ECU was off?
- Which steps does `NeoSysB` control, and which ones EcuM?

### Notes Section

#### 1. Essence
An engine control unit does not stop when the driver turns the key off. It stores data, lets parts cool down and then switches
off its own supply through the **main relay**. The signal of the key is called **terminal 15**. AUTOSAR describes the phases of an
ECU (SWS EcuM 7.1) and its shutdown (7.4), but terminal 15 and the main relay belong to the project. General topics:
[Mode Management](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md) and
[Power Management](../../../../../02_Software/03_Microcontrollers/09_Power-Management/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSysB` is the system control. It reads terminal 15, runs the state machine of the ECU, collects the reasons to stay awake,
controls the main relay and handles the time while the ECU is off.

##### Position
Cluster *System Services*, beside EcuM and above the drivers.

```mermaid
flowchart TB
  KEY["Terminal 15"] --> T["neo_T15"]
  T --> ST["neo_SyC_States<br/>state machine"]
  USR["Packages with a reason<br/>to stay awake"] -->|"user"| ST
  ST -->|"which tasks run"| OS["neo_OsShell<br/>in NeoOs"]
  ST -->|"start of the shutdown"| E["EcuM in NeoESM"]
  E --> SD["neo_SyC_ShutdownServices<br/>wakeup during shutdown?"]
  E --> R["neo_MRly<br/>main relay"]
  RTC["neo_SyC_Rtc<br/>time while off"] --> FN["Functions that need<br/>the off-time"]
  ST --> A["NeoSysA<br/>older names"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef oth fill:#e0e0e0,color:#222222
  class E srv
  class USR,FN app
  class T,ST,SD,R,RTC,A cdd
  class KEY,OS oth
```
*`neo_SyC_States` is the centre. It decides when the end begins; EcuM then carries out the last steps.*

##### Folder tree
| Module folder | Role |
|---|---|
| `neo_SyC` | Common frame for the `neo_SyC_*` parts: initialisation, cyclic function and shutdown calls |
| `neo_SyC_States` | State machine of the ECU, and the users that keep it awake |
| `neo_T15` | Reads and filters terminal 15, with its own initialisation and cyclic function |
| `neo_MRly` | Main relay: control, sensing, diagnosis; also with its own functions |
| `neo_SyC_Power` | Reasons for power-on, and the switch-off |
| `neo_SyC_PowerUnderVoltage` | Handles a low supply voltage |
| `neo_SyC_Rtc` | Clock that continues while the ECU is off: length of the off-time, timer for a wakeup |
| `neo_SyC_ShutdownServices` | Checks for a wakeup while the shutdown is running |
| `neo_SyC_ObservationCounter` | Counts events of the system for a later analysis |

##### Files by role
- **Static C**: `neo_SyC_States` has one file per part of the end, for example `neo_SyC_States_PostDrive.c` and
  `neo_SyC_States_PrepareShutdown.c`.
- **Generator**: each module has templates (`.xpt`), workflows and its own parameter definition, because AUTOSAR defines no such
  module.
- **Manifest**: one `.neobam` file per module.
- **Project C code**: in `NeoConf`, for the decisions that no parameter can express.

##### Configuration and generated output
`NeoConf/NeoSysB` has one folder per module. Three of them also hold C code of the project:

| Folder in `NeoConf/NeoSysB` | Project code for |
|---|---|
| `neo_SyC_States` | Conditions of the state machine |
| `neo_T15` | Source and diagnosis of terminal 15 |
| `neo_MRly` | Integration of the relay |

| Generated in `_neoout` | Content |
|---|---|
| `neo_SyC_States_Users_Cfg.c` | List of all users that can keep the ECU awake |
| `neo_T15_Cfg.c`, `neo_MRly_PBcfg.c` | Settings of both modules |
| `neo_SyC_States_Report.txt` | Users and their rights as text |
| `neo_SyC_ObservationCounter_Report.txt` | The counters as text |

> [!TIP]
> "Why does the ECU not switch off?" Open the report of `neo_SyC_States`. It lists every user, so you know which packages
> can be the reason. A user is declared by the package that needs it, not in `NeoSysB`. Functions with older
> names share one user, which `NeoSysA` declares.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Many packages | "I still need time", as a configured user |
| In | Drivers and I/O | Level of terminal 15, sense line of the relay |
| Out | `NeoOs` | Change of the task list between the phases of the ECU |
| Out | EcuM | Start of the shutdown |
| Out | `NeoSysA` and direct users | State of the ECU, terminal 15, relay |
| Out | Functions with off-time | How long the ECU was off |

##### Scheduling
The cyclic functions run in a cyclic task. During the shutdown another set of tasks is active, and the check for a wakeup
runs in one of these shutdown tasks. EcuM calls the first and last functions from its start and shutdown lists.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Phases of the ECU (7.1), shutdown (7.4) | Shared: decision in `neo_SyC_States`, execution in EcuM |
| Wakeup sources (7.6.2) | Detection during shutdown in `neo_SyC_ShutdownServices` |
| Terminal 15, main relay, off-time | No standard module |

##### Related topics
- [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md): the states one after another
- [Real-time clock](../../../../../02_Software/03_Microcontrollers/11_RTC/README.md)
- [NeoESM](08_NeoESM.md) and [NeoSysA](10_NeoSysA.md): the two neighbours

#### 4. Elsewhere
Battery-powered devices have the same pattern: each part of the software holds a "keep awake" request, and the device sleeps
when no request is left.

### Summary Section
<!-- Written by me, from memory, after practising. -->
