---
id: atlas-application-supervisor-n-01-neoesc
title: "NeoESC — engine-synchronous tasks and the sample time"
kind: package
packages: [NeoESC, NeoEpm, NeoConf, Rte]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "7.3.9" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.8" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_TaskLink" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack" }
    - { package: NeoESC, path: "NeoESC/__NeoESC" }
    - { package: NeoConf, path: "NeoConf/NeoConfAr/NeoESC_Ladp" }
status: reviewed
---

# Cornell Notes

## Topic: NeoESC — engine-synchronous tasks and the sample time

### Cue Column
- Which two jobs does the package do?
- Who chooses the crank angle, and who starts the task?
- Where does a control function get the time since its last run?
- Which files are generated from the OS configuration?
- Why does the package need an adapter in `NeoConf`?

### Notes Section

#### 1. Essence
Some work in an engine controller belongs to a crank angle and not to a time. The time between two runs of such a task
changes with the engine speed, so an integrator or a filter must ask how long ago it ran. A component with a plain
timing event does not have this problem, because its period is fixed in the configuration (SWS_RTE 4.2.2.8).
General topic: [Timing and multicore](../../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoESC` stands for engine synchronous control. It has two jobs:

1. **Task link.** It turns an event of the engine position package into the start of the right engine-synchronous task.
2. **Sample time.** It tells an application function how much time has passed since the last run of its task. This works in
   time-based tasks too.

The package does not calculate the engine position and does not choose the angle of the next event. Both are the job of
`NeoEpm`.

##### Position
Cluster *Application Supervisor*, layer: application. The package lies between the position driver, the operating system
and all application domains.

```mermaid
flowchart LR
    EPM["NeoEpm:<br/>angle event"] --> LAD["NeoESC_Ladp<br/>adapter in NeoConf"]
    LAD --> TL["NeoESC_TaskLink:<br/>which task is next?"]
    TL --> PRE["Pre-task and<br/>synchronous tasks"]
    OSC["OS configuration"] -->|"task periods"| ST["NeoESC_Stack:<br/>sample time"]
    PRE -->|"push and pop"| ST
    TIME["Time-based tasks"] -->|"push and pop"| ST
    ST -->|"time since last run"| DOM["Application<br/>domains"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef cdd fill:#fff3b0,color:#4a3f10
    classDef os fill:#e0e0e0,color:#222222
    class LAD,TL,ST,DOM app
    class EPM cdd
    class PRE,TIME,OSC os
```
*Left: an angle event leads to the start of a task. Right: synchronous and time-based application tasks get their sample time
from the same place.*

##### Folder tree

| Module folder | Role |
|---|---|
| `NeoESC_TaskLink` | Accepts the event, keeps one chain of tasks running at a time, starts the next task |
| `NeoESC_Stack` | Keeps the sample time of each running task on a stack, one stack for each core |
| `__NeoESC` | Data for the whole package: conversion rules, system constants, predefined variants |

##### Files by role
- **Static C**: `neoesc_tasklink.c` and `neoesc_stack.c`, each with a header for users and one for internal use.
- **Component descriptions**: `*_SWCD.arxml` with ports and runnables. Most events are generated. The task link also has a `*_BSWMD.arxml`,
  because it owns a software interrupt.
- **Execution order**: `*_EOC.arxml` files say what must run before what inside a task.
- **Parameter definitions**: `*_EcucParamDef_confrules.arxml`.
- **Generators**: a Perl script in each of the two modules fills the template files for C, header and ARXML. The stack
  module also brings a small Java build action.

##### Configuration and generated output
There is little to configure in the package itself. Its generators read what the project has already decided: the core
definitions, the OS tasks and the scheduling extension.

| Output in `_neoout` | Content |
|---|---|
| `neoesc_stack_auto_cfg.c` and `.h` | Table with the periods of the time-based tasks that use the stack, for each core |
| `neoesc_tasklink_auto_cfg.c` and `.h` | Link between the package's own task names and the real OS tasks |
| `*_auto_events_SWCD.arxml` | Events that start the runnables of the package, for the RTE generator |
| `*_cfg_report.html` | A readable report for each module |

If a project changes the period of a task, the table follows with the next build. Nobody edits it by hand.

##### Interfaces in and out
- **In**: the adapter calls the function that announces an angle event. Ports bring the segment time from `NeoEpm`.
- **Out to the OS side**: a software interrupt that starts the first pre-task of a chain, and triggers for the tasks after it.
  The [RTE](../../../10_RTE-and-Legacy-Processes/README.md) connects each trigger to the runnables of a synchronous task.
- **Out to the domains**: a public variable with the sample time, and a short macro for it. The variable is an integer.
  The header also declares a floating-point form for projects that need it. A component with ports can ask through a
  client-server operation instead.

`NeoESC_Ladp` in `NeoConf/NeoConfAr` is an **adapter**. It gives code of the older kind a plain C function, while the task
link itself is written as a component with ports. Look there first when a call seems to end nowhere.

##### Scheduling
The package is a part of the schedule. The body of an application task calls a push before its functions and a pop after them.
A synchronous task can have more pairs inside, because some functions need the time of a full segment and others the time of a
part. Not every task of the ECU has a push. So look for it before you use the sample time in a new task. The task link runs in
the pre-task and again at the end of a chain. The entries are in the schedule file of
`NeoConf/NeoOsShell`. A push without its pop would give the interrupted task a wrong time, so always look at both.

##### AUTOSAR mapping

| Part | AUTOSAR view |
|---|---|
| `NeoESC_TaskLink` | Component of the type *complex device driver*, with external trigger events |
| `NeoESC_Stack` | Application component that offers the sample time as a client-server operation |
| Task start by crank angle | Not a standard module |

The guideline for complex drivers says that usually only the RTE and the BSW Scheduler use OS objects and services
(EXP_CDDDesignAndIntegrationGuideline 7.3.9). Starting tasks through triggers fits this idea. The package still asks the OS
directly for some facts, such as the state of a task or the id of the running one.

##### Related topics
- [OS and scheduling](../../../09_OS-and-Scheduling/README.md): task set, generated task bodies
- [Complex drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md): how an angle becomes an event
- [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md): the sample-time stack step by step
- [Complex driver packages](../../10_Complex-Drivers/README.md) of this atlas

#### 4. Elsewhere
The open engine controllers rusEFI and Speeduino also plan work by crank angle, with scheduler code of their own. rusEFI calls
its fuel scheduler at every tooth of the trigger wheel. Speeduino sets its ignition schedules from the crank angle and lets a
timer interrupt run them.

### Summary Section
<!-- Written by me, from memory, after practising. -->
