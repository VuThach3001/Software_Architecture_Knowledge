---
id: ecu-function-map-n-22-supervisor-services-and-switches
title: "Function map: supervisor services and switches"
kind: concept
packages: [NeoESC, NeoHESrv, NeoSysVar, NeoSIA]
sources:
  code:
    - { package: NeoESC, path: "NeoESC" }
    - { package: NeoHESrv, path: "NeoHESrv" }
    - { package: NeoSysVar, path: "NeoSysVar" }
    - { package: NeoSIA, path: "NeoSIA" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: supervisor services and switches

### Cue Column
- Which component starts the engine-synchronous tasks?
- Where does a control function get the time since its last run?
- Which helpers support engines with several cylinder banks?
- Which component reads and writes a software switch?
- Which two subjects share the package `NeoSIA`?

### Notes Section

#### 1. Essence
The engine functions of the other maps calculate air, fuel, torque or temperatures. The components of this note do none
of that. They offer services that many functions need, and they belong to the cluster *Application Supervisor*.

There are four subjects:

- **Schedule.** Some calculations must follow the turning engine and not the clock. One part starts their tasks. Another
  part tells each function how much time has passed since its task last ran, because this time changes with the engine
  speed.
- **Bank helpers.** A **bank** is a group of cylinders with its own air or exhaust path. Helpers combine the values of
  several banks or cylinders into one.
- **Software switches.** A switch is a small stored number. A function reads it while it runs and selects one of its
  variants.
- **Immobiliser and access protection.** These parts belong to the security of the vehicle and of the control unit.

The services know little about the engine functions. The dependency goes the other way: the engine functions ask, the
services answer. That is why a list of their users would be long, while a list of their own inputs is short.

```mermaid
flowchart LR
    POS["Engine position"] --> TL["Task link:<br/>starts tasks"]
    POS --> ST["Sample time<br/>stack"]
    TL --> TSK["Engine-synchronous<br/>tasks"]
    TSK --> FN["Engine and vehicle<br/>functions"]
    ST -->|"time since last run"| FN
    HE["Bank helpers"] -->|"one value from several"| FN
    SW["Software switches"] -->|"selected variant"| FN
    NV["Non-volatile<br/>memory"] --> SW
    SEC["Immobiliser and<br/>access protection"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef svc fill:#e6d9ff,stroke:#6a55a0,color:#302448
    classDef cdd fill:#fff3b0,stroke:#a08a30,color:#4a3f10
    classDef os fill:#e0e0e0,stroke:#777777,color:#222222
    class TL,ST,FN,HE,SW,SEC app
    class NV svc
    class POS cdd
    class TSK os
```
*Sample time, bank helpers and switches point to the same box: the engine and vehicle functions are their common user. The
security part stands apart, and its partners are left out.*

#### 2. In the Reference Package
The tables list every component with code. A component in the software does not mean that a project uses it. A dash
means that the component has no single telling partner: it is called from many places, or its partners are left out here.

##### NeoESC: engine-synchronous schedule
The package stands between the engine position, the operating system and the application functions.

| Component | What it does | Works with |
|---|---|---|
| `NeoESC_TaskLink` | Starts the engine-synchronous tasks in the right order after an angle event | from `NeoEpmSeq_EveHndlr` |
| `NeoESC_Stack` | Provides each running task with the time since its last run | from `NeoEpmCrS_Seg` |

The second component also serves time-based tasks. It works like a stack: when a more urgent task interrupts a running one,
the older time is put aside and comes back afterwards.

##### NeoHESrv: helpers for several banks
The name does not say it, but these are helpers for engines with more than one bank. None of them controls anything.

| Component | What it does | Works with |
|---|---|---|
| `NeoHESrv_Lib` | Combines values of banks or cylinders into minimum, maximum, sum or average | to `NeoExhMod_Co`, to `NeoAirLib_TMon` |
| `NeoHESrv_RCVnsync` | Copies the values of the bank of the current cylinder into common variables | from `NeoEpmSeq_StateMn` |

`NeoHESrv_MacroDef` and `__NeoHESrv` contain headers only. The macros of the first one build variable names for each bank,
so a function is written once and built for each bank.

##### NeoSysVar: software switches
A switch can come from the calibration data set or from non-volatile memory. The caller does not see the difference.

| Component | What it does | Works with |
|---|---|---|
| `NeoSSwtS` | Reads and writes software switches that select a function variant | from `NeoSSwtS_CbF` |
| `NeoSSwtS_CbF` | Fills the stored switch block with values from the calibration data set | to `NeoSSwtS` |

##### NeoSIA: immobiliser and access protection
The package holds two subjects: the immobiliser part of the engine control unit, and the access protection for memory.
This map names the subject of each component only. Methods, states and partners are left out on purpose.

| Component | What it does | Works with |
|---|---|---|
| `NeoSIA_Core` | Contains the central part of the immobiliser in the engine control unit | – |
| `NeoSIA_Adapt` | Adapts the immobiliser to the interfaces of the project | – |
| `NeoSIA_CryptoIfc1` | Belongs to the immobiliser, as its interface to the security services | – |
| `NeoSIA_EMSIFC` | Belongs to the immobiliser, as its interface to the engine management | – |
| `NeoAccPr` | Belongs to the access protection for memory ranges | – |
| `NeoAccPrAppl` | Belongs to the access protection, as the interface for other packages | – |

`__NeoSIA` holds a shared header only.

#### 3. Worked Example
**Task:** a colleague has moved a filter into an engine-synchronous function. Now the filter reacts too fast at high
engine speed. Which component do you check?

1. A filter needs the time since its last run. In an engine-synchronous task this time gets shorter when the engine turns
   faster. The colleague may still use a fixed time. Then each run corrects too much, and there are more runs in each second.
2. The right source is `NeoESC_Stack`. Check that the function reads its sample time from there.
3. If it does and the value looks wrong, go one step back. `NeoESC_Stack` takes the segment time from `NeoEpmCrS_Seg`, in the
   engine position package. A **segment** is the crank angle between two neighbouring combustions.
4. If the function does not run at all, the time is not the problem. Then look at `NeoESC_TaskLink`, which starts the task,
   and at `NeoEpmSeq_EveHndlr`, which announces the event.

The map separates two questions that are easy to mix: *does the task run?* and *does it know its time?* Each question has
its own component.

#### 4. Elsewhere
In AUTOSAR a component with a timing event has a fixed period, so it needs no sample time service. A task that follows
the crank angle needs an own trigger, usually from a complex driver. Software switches are related to post-build
variants, but in the standard the variant is selected in the configuration and not by a stored number that a function reads.
For several banks, a component type with one instance per bank would do the job of the macros.

**Related**
- [Package page NeoESC](../../18_Package-Atlas/01_Application-Supervisor/01_learning/01_NeoESC.md)
- [Package page NeoHESrv](../../18_Package-Atlas/01_Application-Supervisor/01_learning/02_NeoHESrv.md)
- [Package page NeoSysVar](../../18_Package-Atlas/01_Application-Supervisor/01_learning/05_NeoSysVar.md)
- [Application supervisor](../../12_Application-Software/01_Application-Architecture/01_learning/04_application_supervisor.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
