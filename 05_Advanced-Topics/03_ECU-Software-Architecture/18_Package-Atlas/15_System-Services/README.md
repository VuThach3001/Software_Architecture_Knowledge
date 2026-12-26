# System Services

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the System Services cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoBSMM — Rule-based mode arbitration of basic software.
- NeoDiaApl — Product side of UDS diagnosis: functions behind data identifiers and routines.
- NeoDiaBas — OBD service handlers and the lists of signals, actuator values, adjustment values and engine tests for diagnosis.
- NeoDiaSrv — Project-specific part of the diagnostic base: hook functions and extensions that NeoDiaBas calls.
- NeoDSMApl — Project side of fault management: central settings, environment data, observers and the reading interface for Dcm.
- NeoDSMBas — Fault management: fault checks, debouncing, event memory, inhibition and the AUTOSAR Dem/FiM adapter.
- NeoOs — AUTOSAR OS with its shell, scheduling extension and target port.
- NeoESM — ECU state manager: init lists, startup, wakeup and shutdown.
- NeoSigQly — Common list of signal quality states with inline functions to set, check and copy them.
- NeoSysA — Adapters that offer the states of NeoSysB under older message and function names.
- NeoSysB — System control: state machine of the ECU, main relay, terminal 15, power and real-time clock.
- NeoWdgS — Watchdog manager and watchdog interface.
- NeoWdgSApl — Common configuration of the watchdog stack and generated functions that report checkpoints of tasks.

## Map
```mermaid
flowchart LR
  subgraph MODE["Life of the ECU"]
    direction TB
    OS["NeoOs<br/>operating system"]
    EM["NeoESM<br/>EcuM"]
    SB["NeoSysB<br/>system control"]
    SA["NeoSysA<br/>older names"]
    BM["NeoBSMM<br/>BswM"]
    EM --- OS
    SB --> EM
    SA --- SB
    EM --> BM
  end
  subgraph DIAG["Diagnosis and faults"]
    direction TB
    DA["NeoDiaApl<br/>product, UDS"]
    DB["NeoDiaBas<br/>OBD services, lists"]
    DS["NeoDiaSrv<br/>project part"]
    MA["NeoDSMApl<br/>project side"]
    MB["NeoDSMBas<br/>fault manager"]
    DA --> DB
    DB --> DS
    DB --> MB
    MA --- MB
  end
  subgraph WDG["Supervision"]
    direction TB
    WA["NeoWdgSApl<br/>configuration, reports"]
    WS["NeoWdgS<br/>WdgM, WdgIf"]
    WA --> WS
  end
  classDef srv fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef app fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class EM,BM,WS srv
  class SB,SA,DB,DS,MB,WA cdd
  class DA,MA app
  class OS oth
```
*Three groups. In each pair with similar names, one package holds the general mechanism and the other one the project part or the adapter. `NeoSigQly` is missing here, because it is a small library for all packages.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoBSMM — the mode manager with its rules](01_learning/01_NeoBSMM.md) · [practice](04_practice/01_NeoBSMM.toml) | `01_learning/01_NeoBSMM.md` | reviewed |
| 02 | [NeoDiaApl — what a tester reads and starts in this product](01_learning/02_NeoDiaApl.md) · [practice](04_practice/02_NeoDiaApl.toml) | `01_learning/02_NeoDiaApl.md` | reviewed |
| 03 | [NeoDiaBas — OBD service handlers and the lists behind diagnosis](01_learning/03_NeoDiaBas.md) · [practice](04_practice/03_NeoDiaBas.toml) | `01_learning/03_NeoDiaBas.md` | reviewed |
| 04 | [NeoDiaSrv — the project part of the diagnostic base](01_learning/04_NeoDiaSrv.md) · [practice](04_practice/04_NeoDiaSrv.toml) | `01_learning/04_NeoDiaSrv.md` | reviewed |
| 05 | [NeoDSMApl — the project side of fault management](01_learning/05_NeoDSMApl.md) · [practice](04_practice/05_NeoDSMApl.toml) | `01_learning/05_NeoDSMApl.md` | reviewed |
| 06 | [NeoDSMBas — the native fault manager and its AUTOSAR adapter](01_learning/06_NeoDSMBas.md) · [practice](04_practice/06_NeoDSMBas.toml) | `01_learning/06_NeoDSMBas.md` | reviewed |
| 07 | [NeoOs — the operating system package](01_learning/07_NeoOs.md) · [practice](04_practice/07_NeoOs.toml) | `01_learning/07_NeoOs.md` | reviewed |
| 08 | [NeoESM — the ECU state manager](01_learning/08_NeoESM.md) · [practice](04_practice/08_NeoESM.toml) | `01_learning/08_NeoESM.md` | reviewed |
| 09 | [NeoSigQly — one set of words for signal quality](01_learning/09_NeoSigQly.md) · [practice](04_practice/09_NeoSigQly.toml) | `01_learning/09_NeoSigQly.md` | reviewed |
| 10 | [NeoSysA — adapters from system control to older names](01_learning/10_NeoSysA.md) · [practice](04_practice/10_NeoSysA.toml) | `01_learning/10_NeoSysA.md` | reviewed |
| 11 | [NeoSysB — system control, from terminal 15 to power-off](01_learning/11_NeoSysB.md) · [practice](04_practice/11_NeoSysB.toml) | `01_learning/11_NeoSysB.md` | reviewed |
| 12 | [NeoWdgS — watchdog manager and watchdog interface](01_learning/12_NeoWdgS.md) · [practice](04_practice/12_NeoWdgS.toml) | `01_learning/12_NeoWdgS.md` | reviewed |
| 13 | [NeoWdgSApl — common configuration and generated reports for the watchdog stack](01_learning/13_NeoWdgSApl.md) · [practice](04_practice/13_NeoWdgSApl.toml) | `01_learning/13_NeoWdgSApl.md` | reviewed |

### Which package do I open?
The names are close to each other. This table separates them.

| Package | Holds | Open it for | Not here, but in | Project values |
|---|---|---|---|---|
| `NeoBSMM` | BswM: rules that switch **modes of communication** | "This bus state changed, what happens?" | Start and shutdown of the ECU: `NeoESM` | `NeoConf/NeoBSMM`; the rules in `NeoComVeh` and `NeoComDia` |
| `NeoESM` | EcuM: **init lists**, start, wakeup, shutdown | Order of the initialisation | The decision to stay awake: `NeoSysB` | `NeoConf/NeoESM` |
| `NeoSysB` | **System control**: state machine, terminal 15, main relay, off-time | "Why is the ECU still on?" | Older message names: `NeoSysA` | `NeoConf/NeoSysB` |
| `NeoSysA` | **Adapters** from `NeoSysB` to older names | A message about terminal 15, the main relay or the ECU state under an older name | The decision behind it: `NeoSysB` | none |
| `NeoDiaApl` | **Product side of UDS**: data identifiers, routines | One value or routine of the tester | The protocol: `NeoComDia` | `NeoConf/NeoComDia` |
| `NeoDiaBas` | **Generic base**: OBD services; signals, actuator values, adjustment values, engine tests | An OBD service, an entry in one of the four lists | The project part: `NeoDiaSrv` | `NeoConf/NeoDiaBas` |
| `NeoDiaSrv` | **Project part of `NeoDiaBas`**: hooks, folders with `Extd` | What a project adds to an OBD service | The generic mechanism: `NeoDiaBas` | `NeoConf/NeoDiaBas` |
| `NeoDSMBas` | **Fault manager**: checks, debouncing, memory, permission; adapter for Dem and FiM; Det | Reporting a fault, permission of a function | Reading by Dcm: `NeoDSMApl` | `NeoConf/NeoDSMApl`; Det in `NeoConf/NeoDSMBas` |
| `NeoDSMApl` | **Project side of the fault manager**: settings, environment data, observers | Reading trouble codes, data saved with a fault | The mechanism: `NeoDSMBas` | `NeoConf/NeoDSMApl` |
| `NeoWdgS` | **WdgM and WdgIf** | The supervision itself | The drivers: `Mcal` | `NeoConf/NeoWdgS` |
| `NeoWdgSApl` | **Common configuration** of the watchdog stack, generated reports of checkpoints | Where the values of the stack come from | The evaluation: `NeoWdgS` | `NeoConf/NeoWdgS/neo_WdgSConfAdapt` |
| `NeoSigQly` | Words and functions for **signal quality** | Meaning of a signal with `_Sq` | Quality as a reason for inhibition: `NeoDSQ` in `NeoDSMBas` | none |
| `NeoOs` | **Operating system** with shell and scheduling | Tasks, interrupts, schedule | The first start before the OS: `NeoESM` | `NeoConf/NeoOs` |

Two rules help to remember the pairs. *Bas* is the general base, and *Apl* is the part for the product or project;
`NeoWdgSApl` is an exception, because it is a set of generators around `NeoWdgS`. In `NeoSysA` and `NeoSysB` the letters mean
something else: B decides, A adapts.

## In the Reference Package
- Layer: services.
- `NeoBSMM`: 3 module folders; 3 arxml, 26 c, 27 h, 1 java, 22 tpl.
- `NeoDiaApl`: 24 module folders; 28 arxml, 45 c, 89 h, 84 xml.
- `NeoDiaBas`: 17 module folders; 1 arxml, 121 c, 51 h, 42 xml.
- `NeoDiaSrv`: 12 module folders; 1 arxml, 17 c, 26 h, 21 xml.
- `NeoDSMApl`: 12 module folders; 4 arxml, 12 c, 36 h, 25 xml.
- `NeoDSMBas`: 23 module folders; 6 arxml, 150 c, 108 h, 8 tpl, 85 xml.
- `NeoOs`: 10 module folders; 17 arxml, 13 c, 30 h, 77 java, 45 tpl, 2 xml.
- `NeoESM`: 2 module folders; 3 arxml, 17 c, 6 h, 21 tpl.
- `NeoSigQly`: 4 module folders; 1 arxml, 3 h, 2 xml.
- `NeoSysA`: 8 module folders; 1 arxml, 4 c, 17 h, 15 xml.
- `NeoSysB`: 9 module folders; 17 arxml, 27 c, 48 h, 47 tpl.
- `NeoWdgS`: 2 module folders; 4 arxml, 2 c, 4 h, 11 tpl.
- `NeoWdgSApl`: 3 module folders; 3 arxml, 2 h, 9 tpl.
- Package pages: [NeoBSMM](01_learning/01_NeoBSMM.md), [NeoDiaApl](01_learning/02_NeoDiaApl.md), [NeoDiaBas](01_learning/03_NeoDiaBas.md), [NeoDiaSrv](01_learning/04_NeoDiaSrv.md), [NeoDSMApl](01_learning/05_NeoDSMApl.md), [NeoDSMBas](01_learning/06_NeoDSMBas.md), [NeoOs](01_learning/07_NeoOs.md), [NeoESM](01_learning/08_NeoESM.md), [NeoSigQly](01_learning/09_NeoSigQly.md), [NeoSysA](01_learning/10_NeoSysA.md), [NeoSysB](01_learning/11_NeoSysB.md), [NeoWdgS](01_learning/12_NeoWdgS.md), [NeoWdgSApl](01_learning/13_NeoWdgSApl.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
