---
id: ecu-bsw-complex-drivers-n-02-engine-synchronous-control
title: Engine synchronous control
kind: flow
packages: [NeoEpm, NeoESC, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "7.3.9, 7.4" }
  code:
    - { package: NeoEpm, path: "NeoEpm/NeoEpmSeq_EveHndlr", symbols: [NeoEpmSeq_Activate] }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmSeq_StateMn" }
    - { package: NeoESC, path: "NeoESC/NeoESC_TaskLink/neoesc_tasklink.c", symbols: [RE_NeoESC_Proc, RE_NeoESC_Schedule_Proc, CE_NeoESC_ActivateSyncPre] }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack.c" }
    - { package: NeoConf, path: "NeoConf/NeoConfAr/NeoESC_Ladp" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched", symbols: [NeoTask_SyncPre, NeoTask_SyncS0, NeoTask_SyncS1] }
status: draft
---

# Cornell Notes

## Topic: Engine synchronous control

### Cue Column
- Who decides at which crank angle the next task must run?
- What is stored with an angle event, and why?
- Which part does `NeoEpm` play, and which part does `NeoESC` play?
- What happens to an event that arrives while the previous chain still runs?
- Which time step does a control loop see in an engine-synchronous task?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Choose next angle"] --> B["Wait for<br/>this crank edge"]
  B --> C["Store event<br/>time and angle"]
  C --> D["NeoTask_SyncPre<br/>which event was it?"]
  D --> A
  D --> E["Start the task<br/>for this angle"]
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef os fill:#e0e0e0,color:#222222
  class A,B,C cdd
  class D,E os
```
*A closed loop: each event is evaluated and then sets the angle of the next one.*

Some calculations belong to a crank angle, not to a time. An example is the injection of one cylinder, which must
be ready before its piston reaches the top. An OS alarm cannot do this, because it counts time. The engine
position driver must start the tasks.

The CDD guideline says that usually only the BSW Scheduler and the RTE use OS services (7.3.9). It also says that a
driver may cross a core border only inside the module, and otherwise uses ports (7.4). Both points matter here,
because the crank interrupt and the tasks are on different cores.

The note [Engine-synchronous tasks](../../../09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md)
describes the set of tasks and the queue from the OS side. This note looks from the driver side: how an
angle becomes an event, and what the event carries.

#### 2. In the Reference Package

Two packages share the work:

| Package | Question it answers |
|---|---|
| `NeoEpm`, sequence part | At which angle is the next event, and which type and cylinder does it have? |
| `NeoESC`, task link | Which task must run for this type, and may it start now? |
| `NeoESC`, sample-time stack | How much time has passed since the last run? |

A small adapter in `NeoConf/NeoConfAr/NeoESC_Ladp` lies between them. `NeoEpm` calls a plain function of the adapter,
and the adapter calls `CE_NeoESC_ActivateSyncPre`. Neither call goes through an RTE port.

##### Planning the angles

`NeoEpm` keeps a table with up to two events per cylinder. They have the types **S1** and **S0**. The angle of each entry
is the top dead centre of the cylinder minus a configured distance. Each time the pre-task runs, it does three things:

1. It searches the table for the last entry that the current position has reached. Half an increment of
   deviation is allowed. If this is the same entry as before, no new S1 or S0 task starts.
2. It publishes the event type and the cylinder number.
3. It takes the next entry, converts its angle to an increment and gives this increment to the crank interrupt.
   The interrupt compares its raw count, so the offset from [note 01](01_engine_position_management.md) is added back first.

Step 3 is done by the last of its processes in `NeoTask_SyncPre`. From then on, the crank interrupt compares each edge with
the request. All edges before it cost only the short interrupt.

##### What an event contains

`NeoEpmSeq_Activate` receives an event number, a time stamp and an angle stamp. It first checks a mask: before
synchronisation other event types are allowed than after it. Then it stores all three values in a ring buffer and
asks for the pre-task. The task later reads the oldest entry.

The stamps are important. The task may start late, because other tasks run on its core. It still
calculates with the angle of the edge, not with the angle at which it starts.

A crank edge is only one of the event types. Others are camshaft edges, time-outs, an event from the angle clock, and
a forced event. While the system drives, a 10 ms process creates the forced event when no other event has come for some
time. So the pre-task still runs when no edges arrive.

##### One chain at a time

```mermaid
stateDiagram-v2
  [*] --> New
  New --> Active: event, raise software interrupt
  Active --> Active: chain ends, count above 0, start pre-task directly
  Active --> New: chain ends, count is 0
  note right of Active: an event in this state is only counted
```
*The task link has two states. An event during a running chain is counted and served at the end of the chain.*

A **chain** is the pre-task plus the tasks it starts. The first event raises a software interrupt on core 0, which
activates `NeoTask_SyncPre`. When a chain ends with a counted event, there is no new interrupt. The scheduler function
`RE_NeoESC_Schedule_Proc` already runs on core 0 and triggers the pre-task directly.

##### S1 and S0

In normal running, type S1 starts `NeoTask_SyncS1` and type S0 starts `NeoTask_SyncS0`. The work is divided. For the injector
driver, `NeoTask_SyncS1` sets the pilot injections, which come early, and `NeoTask_SyncS0` sets the main injection. Main
injection data is therefore calculated later, with fresher inputs.

##### The time step

Integrators and filters need the time since their last run. In a 10 ms task this is a constant. In an angle task it
changes with speed. `NeoESC` keeps a stack with the current time step:

| Task | Value on the stack |
|---|---|
| Time tasks | Fixed period from a table for each core |
| `NeoTask_SyncPre` | Time between the last two activations, from the time stamps of the OS. The first run gets 0 |
| `NeoTask_SyncS0`, `NeoTask_SyncS1` | Time of a full segment, or of a part of it |

#### 3. Worked Example

We continue note 01 with the same invented engine: 2,000 rpm, 12° per ms, TDC at 120°, 360° and 600°. Invented
distances: S1 is 132° before TDC and S0 is 84° before TDC.

| TDC | S1 angle | S1 increment | S0 angle | S0 increment |
|---|---|---|---|---|
| 120° | −12° → 708° | 59 | 36° | 3 |
| 360° | 228° | 19 | 276° | 23 |
| 600° | 468° | 39 | 516° | 43 |

The increment is the absolute angle divided by 12°. Our edge at 276° is entry S0 of the cylinder with TDC at 360°.

The interrupt compares raw counts. The offset of 72° from note 01 is 6 increments, so increment 23 is requested as 23 + 6 = 29.
Check: the raw angle 2508° is 348° within its cycle, and 348 / 12 = 29.

| Step | t (ms) | Angle | Where | What |
|---|---|---|---|---|
| 1 | 0.000 | 276.00° | Timer module | Stores time and angle |
| 2 | 0.010 | 276.12° | Crank interrupt, core 4, priority 28 | Raw count 29 was requested, so it stores the event |
| 3 | 0.040 | 276.48° | Software interrupt, core 0, priority 1 | Activates the pre-task |
| 4 | 0.060 | 276.72° | `NeoTask_SyncPre`, core 0, priority 11 | Type S0, next event at 468° |
| 5 | 0.400 | 280.80° | `NeoTask_SyncS0`, core 0, priority 11 | Starts the segment work |

The times are invented. Each angle is 276° + 12 · t. Step 5: 276 + 12 · 0.4 = 280.8°.

**Next event.** After 276° comes S1 of the next cylinder at 468°, increment 39. The distance is 468 − 276 = 192°.
At 12° per ms this takes 16 ms, or 16 increments. Until increment 39 (raw count 45) the crank interrupt sends no event.

**Time steps.** The event before 276° was at 228°. The pre-task therefore gets about 48 / 12 = 4 ms. The full segment
is 240 / 12 = 20 ms. A filter in `NeoTask_SyncS0` that uses the full segment works with 20 ms, because it runs once per
segment.

#### 4. Elsewhere

| Point | Reference package | Alternative |
|---|---|---|
| Next event | Calculated in the pre-task for each event | Fixed interrupt every N edges, and the software counts |
| Late events | Counted, then served in order | OS queues several activations of the task |
| Link to tasks | Software interrupt and RTE trigger | OS schedule table that is adjusted to the angle |

A fixed interrupt every N edges is simple, but the angles cannot change with the operating mode.

**Related**
- [01 · Engine position management](01_engine_position_management.md)
- [03 · Injector valve driver](03_injector_valve_driver.md)
- [Atlas · Application supervisor](../../../18_Package-Atlas/01_Application-Supervisor/README.md)
- [IO hardware abstraction and complex drivers](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
