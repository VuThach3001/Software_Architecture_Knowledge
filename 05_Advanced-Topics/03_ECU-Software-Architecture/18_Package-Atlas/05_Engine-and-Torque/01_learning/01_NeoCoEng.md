---
id: atlas-engine-and-torque-n-01-neocoeng
title: "NeoCoEng — engine state and operating mode for all functions"
kind: package
packages: [NeoCoEng, NeoEngStrt, NeoPwrTrn, NeoEpm, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.2" }
  code:
    - { package: NeoCoEng, path: "NeoCoEng/__NeoCoEng" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEng_StEng" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEng_NeoConf" }
    - { package: NeoConf, path: "NeoConf/NeoCoEng" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCoEng — engine state and operating mode for all functions

### Cue Column
- What is the difference between the engine state and the operating mode?
- Which folder prefix belongs to which of the two?
- Where is the list of functions that may ask for a mode?
- Why does the package contain adapters?

### Notes Section

#### 1. Essence
Many functions of an engine controller need the answer to two questions. Is the engine standing, starting, running or
stopping? This is the **engine state**. In which way should it run at the moment, for example normally or in a mode that
heats the exhaust system? This is the **operating mode**. One owner for each answer keeps all functions in step.
General topic: [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCoEng` is that owner for both answers. It holds the state machine of the engine and the coordinator of the operating
modes. Both results are published as values, and other functions only read them.

The page shows the structure. The states, the modes and the conditions for a change are project data and are left out.

##### Position
Cluster *Engine and Torque*, application layer. It reads from several packages, and very many read from
it.

```mermaid
flowchart LR
    START["NeoEngStrt:<br/>start events"] --> ST["Engine state<br/>NeoCoEng_..."]
    PTR["NeoPwrTrn:<br/>powertrain requests"] --> ST
    POS["NeoEpm:<br/>engine speed"] --> ST
    DEM["Functions that<br/>ask for a mode"] --> OM["Operating mode<br/>NeoCoEOM_..."]
    ST --> USE["Torque, injection,<br/>air, exhaust"]
    OM --> USE
    classDef app fill:#cfe8ff,color:#152f43
    classDef cdd fill:#fff3b0,color:#4a3f10
    class START,PTR,ST,DEM,OM,USE app
    class POS cdd
```
*Two coordinators live in one package. They have different inputs and nearly the same readers.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoCoEng_StEng` | State machine of the engine |
| `NeoCoEng_StAdpr` | Adapter: translates the state for functions that read an older, coarser signal |
| Further `NeoCoEng_...` folders | Wishes and releases for start and stop, wishes to the powertrain, monitoring, values for a diagnostic tester |
| `NeoCoEOM_Trans`, `NeoCoEOM_Co` | Collect the mode demands and select one of them |
| `NeoCoEOM_SwtTSync`, `NeoCoEOM_SwtNSync`, `NeoCoEOM_RmpCalc` | Carry out a mode change and calculate its ramp |
| `NeoCoEOM_Lib` | Functions with which readers compare modes and blend values |
| Further `NeoCoEOM_...` folders | Adapter for older signals, shared definitions |
| `NeoEngDa_PwrEng` | Reference values of the engine for other functions |
| `NeoCoEng_NeoConf` | Generator, see below |
| `__NeoCoEng`, `__NeoCoEOM` | Shared headers and data of the two groups |

The letters `EOM` stand for *engine operating mode*. They are the quickest way to tell the two groups apart.

##### Files by role
The usual roles are in the [common pattern](../README.md#the-common-pattern). Special here is `NeoCoEng_NeoConf`. It has no
component. It holds a build action (`neocoeng_conf.neobam`), a script, templates and the rules for the configuration files.

##### Configuration and generated output
`NeoConf/NeoCoEng` holds the list of functions that can ask for an operating mode. During the build the generator in
`NeoCoEng_NeoConf` reads such lists and writes headers, descriptions of variables and reports to `_neoout`, for example
`neocoeng_auto_conf.h` and `neocoeng_report.txt`.

The generator does not serve this package alone. `NeoEngStrt`, `NeoTME` and `NeoSysCo` describe their lists in the same
form. So a build error of this generator can have its cause in the configuration of another package.

##### Interfaces in and out
- **In**: the events of the start from `NeoEngStrt`, requests of the powertrain from `NeoPwrTrn`, the engine speed from
  `NeoEpm`, and mode demands from many functions.
- **Out**: the engine state, the present and the next operating mode and a ramp factor between them. Torque, injection,
  air and exhaust packages read these values.

More than one signal carries an engine state: the fine one, the older and coarser one, and a further state for additions.
Check first which of them a component reads.

##### Scheduling
The decisions about state and mode are time-based. The change of a mode also has an engine-synchronous part, because the
values for an injection must move in step with the injections.

##### AUTOSAR mapping
EXP_AIPowertrain places the management of engine modes, including those for start and stop, in *Engine Torque Mode
Management* (5.3.2). The package is an application component of the older kind, with messages and processes.

##### Related topics
- [NeoEngStrt](04_NeoEngStrt.md): delivers the start events
- [Powertrain and vehicle packages](../../07_Powertrain-and-Vehicle/README.md): origin of start and stop requests
- [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md): messages and processes

#### 4. Elsewhere
A central mode manager with many readers is a common pattern, because it avoids that each function guesses the state itself.

### Summary Section
<!-- Written by me, from memory, after practising. -->
