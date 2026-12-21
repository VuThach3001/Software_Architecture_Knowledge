---
id: ar-watchdog-stack-n-01-watchdog-manager-supervision-types
title: Watchdog manager supervision types
kind: concept
packages: [NeoWdgS, NeoWdgSApl, Mcal, NeoBswLib, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogManager, section: "1.1, 4.1, 7.1.1, 7.1.2, 7.1.3, 7.2.1, 7.2.2.2, 7.2.3, 7.4.2, 8.5.1" }
  code:
    - { package: configuration_output, path: "_neoout/WdgM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/WdgM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/neo_WdgDeadline_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_WdgAlv_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: configuration_output, path: "_neoout/neo_Emm_Cfg.c" }
    - { package: NeoConf, path: "NeoConf/NeoSftyHw/neof_NeoSftyHw_ErrHndlgSrv" }
    - { package: Mcal, path: "Mcal/Wdg" }
    - { package: Mcal, path: "Mcal/neo_Emm" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset" }
    - { package: NeoWdgS, path: "NeoWdgS/WdgM/WdgM.c" }
    - { package: NeoWdgS, path: "NeoWdgS/WdgM/WdgM_Prv.c" }
    - { package: NeoWdgS, path: "NeoWdgS/WdgM/WdgM_Prv.h" }
status: draft
---

# Cornell Notes

## Topic: Watchdog manager supervision types

### Cue Column
- Which question does each of the three supervision types answer?
- Which supervision type can tolerate a few errors before it expires?
- How can one checkpoint be both the start and the end of a deadline?
- What happens to all cores when one supervised task comes too late?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  T["Supervised code"] -->|"WdgM_CheckpointReached"| A["Alive<br/>Is the count right?"]
  T --> D["Deadline<br/>Is the time between two points right?"]
  T --> L["Logical<br/>Is the order right?"]
  A & D & L --> S["Local status<br/>one per supervised entity"]
  S --> G["Global status<br/>one per ECU software"]
  G -->|"OK, FAILED, EXPIRED"| R["Renew the trigger condition"]
  G -->|"STOPPED"| Z["Set the trigger condition to 0"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef svc fill:#e6d9ff,color:#302448
  class T app
  class A,D,L,S,G,R,Z svc
```
*Three checks feed one status per entity. The global status decides whether the hardware watchdogs may still be serviced.*

A hardware watchdog can only see that somebody serviced it. It cannot see which task stopped
running. The Watchdog Manager (WdgM) closes this gap. It watches selected parts of the software
and lets the watchdog drivers continue only while all of them behave.

Two terms are needed first (1.1):

- A **supervised entity** is one unit of supervision, for example a software component.
- A **checkpoint** is a point in its code. The code reports it with `WdgM_CheckpointReached`.

##### The three supervision types

| | Alive | Deadline | Logical |
|---|---|---|---|
| Question | Did the checkpoint arrive often enough, and not too often? | Was the time between a start and an end checkpoint inside the limits? | Did the checkpoints come in an allowed order? |
| Typical use | Cyclic code | Code with a time limit between two steps | Code with a fixed sequence |
| Configured with | Expected count, two margins, reference cycle | Minimum and maximum time | A graph of allowed transitions |
| Checked in | `WdgM_MainFunction` | `WdgM_CheckpointReached` for early and late arrival, main function for timeouts | `WdgM_CheckpointReached` |

The rows follow 7.1.1, 7.2.1, 7.2.2.2 and 7.2.3. The timeout check matters: without it, an end checkpoint that never
arrives would never be measured. It is an optional setting (7.2.2.2).

##### From one bad result to a reset

1. A bad result changes the local status of the entity. Only alive supervision can be given a
   tolerance. It then goes to FAILED first and can recover. A bad deadline or logical result
   leads to EXPIRED at once (7.1.2).
2. The main function derives one global status from all local ones. An expired entity leads to EXPIRED for a
   configurable number of cycles, or directly to STOPPED if that number is 0 (7.1.3).
3. STOPPED is final. WdgM sets the trigger condition of the watchdogs to 0, and the hardware
   resets the controller (7.4.2).

#### 2. In the Reference Package

The generated file `_neoout/WdgM_Cfg.c` shows that only one of the three types is used. The numbers are for the mode "Run":

| Item | Configured |
|---|---|
| Supervised entities | 1, for the basic software |
| Checkpoints | 8 |
| Alive supervisions | **0** |
| Deadline supervisions | **8** |
| Logical supervisions | **0** (no internal and no external graph) |
| Tolerated cycles in EXPIRED | 0 |

The eight deadlines cover six cores. They watch operating system tasks, not single software components.

| Checkpoint in | Cores | Maximum time |
|---|---|---|
| Background task | 0 to 5, one each | 300 ms |
| 1 ms task | 1 | 1.9 ms |
| 10 ms task | 2 | 19 ms |

##### One checkpoint, used as start and end

In all eight cases the start checkpoint and the end checkpoint are the same, and the minimum is 0.
Each call closes the last measurement and starts the next one. The deadline therefore limits the
**time between two runs of the same task**. This does the job that alive supervision usually has, but
with a time measurement instead of a counter. The WdgM code has a special branch for equal checkpoints. The
standard only describes that the end checkpoint clears the time stamp (7.2.2.2). An adapter for alive supervision, `neo_WdgAlv`,
is present, but no task is configured in it.

##### Who calls the checkpoints

The module `neo_WdgDeadline` is generated with one small function per checkpoint. The function in
the 10 ms task has two extra jobs:

1. It switches WdgM from the mode "Initial", which has no supervision, to the mode "Run".
2. On its first active pass it also reports the six background checkpoints. The time measurement
   then runs even for a background task that never starts.

##### Differences from the standard

| Topic | R19-11 | Reference package |
|---|---|---|
| Task of `WdgM_MainFunction` | Separate from all tasks that report checkpoints (8.5.1) | `NeoTask_C2_Q1_10ms` calls the checkpoint function and directly after it the main function |
| Cores per supervised entity | One (4.1) | One entity collects checkpoints from six cores |
| `WdgM_Init` | After the OS has started (4.1) | In the driver init list, before the OS starts |
| Time source for deadlines | An OS counter (7.2.2.2) | The system timer of the microcontroller |

The first row has a consequence, which 8.5.1 gives as the reason for its rule. If this 10 ms task hangs, the
main function hangs with it. The timeout check then stops for all eight deadlines, and the global status no longer changes.
The hardware watchdogs still catch the fault: nobody renews their
trigger condition. Note 02 follows that case.

#### 3. Worked Example

![A blocked 1 ms task leads to an expired deadline, a stopped global status and a hardware timeout](assets/01_watchdog_manager_supervision_types-missed-deadline.svg)
*One late task on core 1 stops the service on all six cores. The times belong to the example below.*

The 1 ms task on core 1 blocks right after a checkpoint at t = 0. Assume that the main function
runs at 4 ms, 14 ms and so on, and that the watchdog drivers run at 2 ms, 12 ms and so on.

| Time | What happens |
|---|---|
| 0 ms | Last checkpoint of the 1 ms task. Its time stamp stays stored. |
| 2 ms | The drivers service the hardware as usual. |
| 4 ms | The main function measures 4 ms. The limit is 1.9 ms, so the entity becomes EXPIRED. The tolerance is 0, so the global status becomes STOPPED in the same call. All six trigger conditions are set to 0. |
| 12 ms | The drivers find a count of 0 and do nothing. |
| 32 ms | The 30 ms hardware timeouts, last restarted at 2 ms, run out. |

**What happens at 32 ms?** The first timeout does not reset the controller directly:

1. The watchdog reports the timeout to the error management hardware of the microcontroller. This hardware
   raises an error exception on all six cores and signals the fault on the error pins.
2. The exception handler saves the error flags. On core 0 it calls a configured function, which asks for a
   full system reset.
3. The handler stores the reset reason and triggers the reset by software.

If this software does not react, a second timeout remains as a fallback. It is configured to reset
the controller by hardware. WdgM itself could reset at once or report to Dem, but both options are off here.

**How late can the detection be?** Suppose the main function runs just before the limit, at
1.9 ms. It sees no error yet. The next run comes 10 ms later, at 11.9 ms. So a blocked task is found
at most about 11.9 ms after its last checkpoint, if the main function keeps its period.

If the task is only late and returns after 3 ms, the checkpoint call itself measures 3 ms and marks
the entity as expired. The late return does not save the system.

#### 4. Elsewhere

A project with safety-related control flow would add **logical supervision**: a checkpoint at each
step and a graph of allowed transitions. It finds skipped steps, which a deadline around one task
cannot see. For cyclic tasks, **alive supervision** with a tolerance is the common choice when
single missed cycles are acceptable.

**Related**
- [02 · Watchdog interface](02_watchdog_interface.md)
- [BSW distribution on multicore](../../18_Timing-and-Multicore/01_learning/03_bsw_distribution_on_multicore.md)
- [Microcontrollers · Watchdog](../../../03_Microcontrollers/05_Watchdog/README.md)
- [Reference package · Safety](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/13_Safety/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
