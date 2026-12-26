---
id: atlas-engine-and-torque-n-04-neoengstrt
title: "NeoEngStrt — from the start request to the running engine"
kind: package
packages: [NeoEngStrt, NeoPwrTrn, NeoPtDev, NeoCoEng, NeoTCE, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.1, 5.3.2" }
  code:
    - { package: NeoEngStrt, path: "NeoEngStrt/__NeoEngStrt" }
    - { package: NeoEngStrt, path: "NeoEngStrt/NeoEngStrt_StrtCoor" }
    - { package: NeoEngStrt, path: "NeoEngStrt/NeoStSys_StrtBas" }
    - { package: NeoConf, path: "NeoConf/NeoEngStrt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoEngStrt — from the start request to the running engine

### Cue Column
- Which packages share the work of an engine start?
- What does "end of start" tell the other functions?
- Why does a start need its own torque?
- What do the two prefixes in the package separate?

### Notes Section

#### 1. Essence
During a start an outside machine turns the engine until combustion can keep it running. In this phase the usual values are
not valid: the speed is low and uneven, and the driver demand has no meaning yet. So a start has its own coordination and
its own torque. It ends with an event, the **end of start**, after which the normal functions take over.
General topic: [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoEngStrt` coordinates the start on the level of the engine. It collects what is needed for a start, provides the start
torque and reports the events "start detected" and "end of start". It also handles the case that a new start is wanted
while the engine is still stopping.

The conditions for each step are project data and are not described here.

##### Position
Cluster *Engine and Torque*, application layer. It stands between the wish to start and the state machine of the engine.

```mermaid
flowchart LR
    PTR["NeoPwrTrn:<br/>request to start<br/>or stop"] --> CO["Coordination<br/>NeoEngStrt_..."]
    DEV["NeoPtDev:<br/>starter"] --> CO
    POS["NeoEpm:<br/>speed"] --> CO
    CO --> TRQ["Start torque<br/>NeoStSys_..."]
    CO -->|"start events"| ST["NeoCoEng:<br/>engine state"]
    TRQ --> TQC["NeoTCE and NeoTME:<br/>torque path"]
    CO -->|"end of start"| USE["Other functions"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef cdd fill:#fff3b0,color:#4a3f10
    class PTR,DEV,CO,TRQ,ST,TQC,USE app
    class POS cdd
```
*The package turns one request into two results: events for the state machine and a torque for the torque path.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoEngStrt_StrtCoor` | Coordinates the start |
| A second coordination folder | Place for additions of a project |
| `NeoEngStrt_StrtSysRels` | Readiness of the systems that take part |
| `NeoEngStrt_InjProhb` | Start of the injection |
| `NeoEngStrt_StrtEnd` | Finds the events "start detected" and "end of start" |
| `NeoEngStrt_Strt`, `NeoEngStrt_Stop` | A new start during a stop |
| `NeoStSys_StrtBas`, `NeoStSys_StrtRmp` | Start torque: base value and its course over time |
| Further `NeoEngStrt_...` folders | For example wishes to the powertrain, and an adapter for older signals |
| `__NeoEngStrt` | Shared data |

The two prefixes separate two questions. `NeoEngStrt_` asks "where are we in the start?". `NeoStSys_` asks "how much
torque does the start need?".

##### Files by role
The roles are those of the [common pattern](../README.md#the-common-pattern). Most C files are generated
from a graphical function model on the PC of the developer. A change therefore starts in the model and not in the C file.

##### Configuration and generated output
`NeoConf/NeoEngStrt` holds configuration files for several components of the package. They are lists. The generator in
`NeoCoEng_NeoConf`, a folder of [NeoCoEng](01_NeoCoEng.md), processes them. A search for a generator inside `NeoEngStrt`
therefore finds nothing.

##### Interfaces in and out
- **In**: the request to start or stop from `NeoPwrTrn`, the state of the starter from `NeoPtDev`, the speed from `NeoEpm`,
  temperatures from `NeoTDev`, the time since the last run from `NeoEngTmr`, and the engine state from `NeoCoEng`.
- **Out**: start events to `NeoCoEng`, the start torque to `NeoTCE` and `NeoTME`, and the event "end of start" to many
  other functions, for example timers, fuel supply and energy management.

The loop with `NeoCoEng` is intended: the package reports events, and the state machine answers with a new state.

##### Scheduling
The coordination is time-based. The start torque and a part of the event detection are also calculated
engine-synchronously, because the torque must fit the next combustion.

##### AUTOSAR mapping
AUTOSAR divides the subject as well. EXP_AIPowertrain places the start and stop management of the whole powertrain in the
*Powertrain Coordinator* (5.1), and the modes that carry out a start or stop of the engine in *Engine Torque Mode
Management* (5.3.2). `NeoPwrTrn` and `NeoEngStrt` follow the same border.

##### Related topics
- [NeoCoEng](01_NeoCoEng.md): the state machine that uses the events
- [Device encapsulation](../../08_Device-Encapsulation/README.md): `NeoPtDev` with the starter
- [Powertrain and vehicle packages](../../07_Powertrain-and-Vehicle/README.md): who asks for a start

#### 4. Elsewhere
In many vehicles not only the driver can ask for a start. This is a good reason to separate the request for a start from
its execution.

### Summary Section
<!-- Written by me, from memory, after practising. -->
