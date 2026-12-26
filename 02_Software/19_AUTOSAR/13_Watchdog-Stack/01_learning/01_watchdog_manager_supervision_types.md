---
id: ar-watchdog-stack-n-01-watchdog-manager-supervision-types
title: Watchdog manager supervision types
kind: concept
packages: [NeoWdgS, NeoWdgSApl, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogManager, section: "1.1, 7.1.1, 7.1.2, 7.1.3, 7.2.1, 7.2.2, 7.2.2.2, 7.2.3, 7.3.1, 7.3.2, 7.3.5, 7.4.2, 8.5.1" }
  code:
    - { package: NeoWdgS, path: "NeoWdgS/WdgM" }
    - { package: NeoWdgSApl, path: "NeoWdgSApl" }
    - { package: configuration_output, path: "_neoout/WdgM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/WdgM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/WdgM_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_WdgAlv_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_WdgDeadline_Report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Watchdog manager supervision types

### Cue Column
- Which question does each of the three supervision types answer?
- Which supervision type can tolerate a few errors before it expires?
- Which generated file tells you what is supervised?
- How long can it take from a blocked function to the hardware timeout?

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

`WdgM_MainFunction` runs once per **supervision cycle**. The standard wants it in a task of its own,
separate from the supervised code (8.5.1). Otherwise a hanging task could also stop the check.

##### From one bad result to a reset

1. A bad result changes the local status of the entity. Only alive supervision can be given a
   tolerance. It then goes to FAILED first and can recover. A bad deadline or logical result
   leads to EXPIRED at once (7.1.2).
2. The main function derives one global status from all local ones. An expired entity leads to EXPIRED for a
   configurable number of cycles, or directly to STOPPED if that number is 0 (7.1.3). This delay
   leaves time to clean up, for example to store the cause of the error.
3. STOPPED is final. WdgM sets the trigger condition of the watchdogs to 0, and the hardware
   resets the controller (7.4.2).

#### 2. In the Reference Package

This part shows the structure and the files.

```mermaid
flowchart LR
  C["Configuration<br/>entities, checkpoints, tasks"] --> G["Generators"]
  G --> T["WdgM_Cfg.h, WdgM_Cfg.c<br/>names and tables"]
  G --> F["Checkpoint functions<br/>one per configured task"]
  O["OS task"] -->|"calls"| F
  F -->|"WdgM_CheckpointReached"| M["WdgM<br/>fixed code"]
  T -->|"read by"| M
  classDef app fill:#cfe8ff,color:#152f43
  classDef svc fill:#e6d9ff,color:#302448
  class O app
  class C,G,T,F,M svc
```
*The code of WdgM is the same for every project. The tables and the checkpoint functions are generated.*

##### Two packages

| Package | Content |
|---|---|
| `NeoWdgS` | The standard modules: `WdgM` with fixed code and templates, `WdgIf` with templates (note 02) |
| `NeoWdgSApl` | Adapters between OS tasks and WdgM: `neo_WdgAlv` for alive supervision and `neo_WdgDeadline` for deadline supervision. A third part passes configuration data on to the other modules |

##### Which generated file holds what

| File in `_neoout` | Kind of data |
|---|---|
| `WdgM_Cfg.h` | Switches for optional features, the sizes of the tables, and a symbolic name for each entity and checkpoint |
| `WdgM_Cfg.c` | The tables: entities, supervisions with their limits, the settings of each WdgM mode, and one trigger entry per watchdog |
| `WdgM_Report.txt` | A summary of the general settings as readable text |
| `neo_WdgAlv_Report.txt`, `neo_WdgDeadline_Report.txt` | For each adapter, a table that maps a task to its generated function and checkpoint |

To find out what a build supervises, start with the adapter reports. Then look up the limits in `WdgM_Cfg.c`. A
limit there is a plain number. Check its unit first: the configuration uses seconds, the table a smaller unit.

##### How a checkpoint function is made

1. The configuration of an adapter lists tasks. Each entry refers to one checkpoint of WdgM.
2. The generator runs through the list and writes one small C function per entry.
3. The function calls `WdgM_CheckpointReached` with two symbolic names, one for the entity and one for the
   checkpoint.
4. The integrator places the function in the matching OS task. The report helps with this step.

Nobody types an id by hand. If a new checkpoint moves the numbers, the next generation run updates `WdgM_Cfg.h`.

This note makes no statement about the supervision settings of a particular build.

#### 3. Worked Example

> [!NOTE]
> All values in this example are invented. They do not come from the reference package.

![A blocked function leads to an expired deadline, a stopped global status and a hardware timeout](assets/01_watchdog_manager_supervision_types-missed-deadline.svg)
*One blocked function ends the service of every watchdog that WdgM controls. The times belong to the example below.*

An invented ECU has two cores and one watchdog per core. A function has a start and an end checkpoint.

| Setting | Invented value |
|---|---|
| Deadline between the two checkpoints | 5 to 35 ms |
| Period of the main function | 50 ms |
| Tolerated cycles in EXPIRED | 1 |
| Trigger condition | 120 ms |
| Service period of the drivers | 25 ms |
| Hardware timeout | 80 ms |

The function reports its start checkpoint at t = 0 and then blocks. The drivers run at 15 ms, 40 ms
and so on, the main function at 25 ms, 75 ms and so on.

| Time | What happens |
|---|---|
| 0 ms | The start checkpoint stores its time stamp. |
| 25 ms | The main function measures 25 ms. This is below 35 ms, so all is well. |
| 75 ms | It measures 75 ms. The entity and the global status become EXPIRED. The one tolerated cycle begins, and WdgM still renews the trigger conditions. |
| 115 ms | The drivers service the hardware for the last time. |
| 125 ms | The tolerance is used up. The global status becomes STOPPED, and both trigger conditions are set to 0. |
| 140 ms | The drivers find a count of 0 and do nothing. |
| 195 ms | The hardware timeouts, last restarted at 115 ms, run out: 115 + 80. |

**How late can it be?** Add the worst case of each step:

1. The main function runs just before the limit, at 35 ms, and sees no error. The next run finds it
   at 35 + 50 = 85 ms.
2. One tolerated cycle follows: 85 + 50 = 135 ms until STOPPED.
3. The last service can come just before that. The hardware runs out at 135 + 80 = 215 ms at the latest.

The general rule: **limit + main function period × (1 + tolerated cycles) + hardware timeout**. The sum must be
shorter than the time in which the fault becomes dangerous.

If the function is only late and reaches its end checkpoint after 48 ms, the checkpoint call itself measures 48 ms and
records a bad result. The main function at 75 ms then sets the entity to EXPIRED. The late return does
not save the system.

#### 4. Elsewhere

The standard leaves the mix of supervision types to the project, and one entity can use more than one type.
WdgM can also react in other ways than with the trigger condition. It can tell software components through an RTE mode
(7.3.1), report an event to Dem (7.3.2) or reset the microcontroller at once (7.3.5). A small ECU without WdgM
often services its watchdog from one cyclic task. That finds a complete hang, but not a single
blocked function.

**Related**
- [02 · Watchdog interface](02_watchdog_interface.md)
- [BSW distribution on multicore](../../18_Timing-and-Multicore/01_learning/03_bsw_distribution_on_multicore.md)
- [Microcontrollers · Watchdog](../../../03_Microcontrollers/05_Watchdog/README.md)
- [Reference package · Safety](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/13_Safety/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
