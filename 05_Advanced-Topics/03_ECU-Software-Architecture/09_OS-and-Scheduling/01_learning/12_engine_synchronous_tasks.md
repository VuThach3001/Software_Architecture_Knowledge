---
id: ecu-os-and-scheduling-n-12-engine-synchronous-tasks
title: "Engine-synchronous tasks"
kind: flow
packages: [NeoESC, NeoEpm, NeoOs, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.5.1" }
    - { release: R19-11, document: SWS_OS, section: "7.1, 7.9.11, 7.9.12" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_TaskLink/neoesc_tasklink.c", symbols: [RE_NeoESC_Proc, RE_NeoESC_Schedule_Proc, CE_NeoESC_ActivateSyncPre, NeoESC_SyncPreSwActv_Task_Isr] }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched", symbols: [NeoTask_SyncPre, NeoTask_SyncS0] }
status: reviewed
---

# Cornell Notes

## Topic: Engine-synchronous tasks

### Cue Column
- Why does the crank interrupt not activate the segment task directly?
- What are SyncPre, SyncS0, SyncS1, SyncFirst, SyncIni and NeoEpmNoSync?
- How does the task link decide which sync task runs next?
- What happens when a sync event arrives while the previous chain is still running?
- What does the sample-time stack do?
- How is the runtime of sync tasks supervised?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant EPM as Crank ISR (core 4, cat 2)
    participant SWI as SyncPre SW interrupt (core 0, cat 2)
    participant PRE as NeoTask_SyncPre
    participant Q as Pending FIFO
    participant S0 as NeoTask_SyncS0
    participant MO as NeoTask_C0_Q1_NeoMo_SyncS0
    EPM->>SWI: CE_NeoESC_ActivateSyncPre, raise SW interrupt
    SWI->>PRE: activate pre-task
    PRE->>PRE: RE_NeoESC_Proc reads segment type and engine state
    PRE->>Q: enqueue SyncS0
    PRE->>Q: RE_NeoESC_Schedule_Proc dequeues
    Q->>S0: RTE external trigger, if task is suspended
    S0->>S0: segment processes, supervision
    S0->>MO: ChainTask
    MO->>Q: RE_NeoESC_Schedule_Proc, next pending or re-arm SyncPre
```
*A crank-angle event travels from a hardware interrupt through a software interrupt and a pre-task to the segment task, which chains to a monitoring task that looks for more work.*

Combustion engines need work at fixed crank angles, not fixed times: injection and
ignition calculations per cylinder segment. The interval between segments shrinks as
the engine speeds up. An AUTOSAR OS has no notion of angle, so the angle source must
turn into task activations. The standard tools are an ISR that activates a task, or an
RTE *external trigger*: a trigger source releases a trigger, and the RTE activates all
runnables (and their tasks) that listen to it (SWS_RTE 4.5.1). When the angle source
sits on another core, the activation also crosses cores (SWS_OS 7.9.11).

#### 2. In the Reference Package

##### The task set
All sync tasks run on core 0, in `NeoApp_0_Q_1`, with priority 11 — above the 10 ms and
slower rasters, below the 2 ms tasks:

| Task | Started for |
|------|-------------|
| `NeoTask_SyncPre` | every angle event; decides what follows (activation limit 2) |
| `NeoTask_SyncS0`, `NeoTask_SyncS1` | the two segment interrupt types in normal running |
| `NeoTask_SyncFirst` | the first segment after synchronisation, or after a suppressed one |
| `NeoTask_SyncIni` | (re-)initialisation of engine-position data |
| `NeoTask_NeoEpmNoSync` | angle events without engine synchronisation; mainly for measurement |
| `NeoTask_C0_Q1_NeoMo_Sync<…>_Task` | chained after each sync task; calls the scheduler of the task link |

`NeoTask_SyncS0` is a heavy one: 249 processes and 22 events in the schedule file.

##### From hardware to the pre-task
The engine-position package (`NeoEpm`) owns the crank and cam interrupts on core 4:
category 2 timer and PLL interrupts at priorities 19 to 28. At a sync point the event
handler of the engine-position sequencer (`NeoEpmSeq_Activate` in `NeoEpm/NeoEpmSeq_EveHndlr`)
calls `CE_NeoESC_ActivateSyncPre` through a small adapter in `NeoConf/ConfAr/NeoESC_Ladp`. That function does not activate a task itself; it
raises a **software interrupt**, `NeoIsr_NeoESC_SyncPreSwActv`, a category 2 ISR on
core 0 with priority 1. This moves the work from core 4 to core 0 and from the highest
interrupt levels down to the lowest, so the crank ISR stays short. (A code comment
still speaks of a category 1 caller, which suggests the design predates the current
interrupt set-up — to verify.) If a chain is already active, the function only counts
the request. The software ISR clears itself and activates `NeoTask_SyncPre` through
the task link's ISR entity.

##### The task link decides
`RE_NeoESC_Proc`, the first entry of the pre-task, reads three inputs through the RTE:
the type of the latest engine-position interrupt, the system state and the time since
drive started. For an event internal to engine-position management it queues
`NeoEpmNoSync`; for a (re-)synchronisation event it queues `NeoEpmNoSync` and `SyncIni`. In
drive (once drive time is above zero) or post-drive it queues `SyncS0` or `SyncS1` by
segment type, or `SyncFirst` for the first segment. The queue is a small FIFO of pending sync tasks.

`RE_NeoESC_Schedule_Proc` takes the next entry. It checks the target task's state with
`GetTaskState`: only a `SUSPENDED` task is started, by calling the RTE trigger of that
task's trigger source (`Rte_Trigger_…_TRIGSRC`). If the task is still busy, the error
number is stored per core instead — a lost segment is recorded, not queued twice.

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> ChainActive: angle event, raise SW interrupt
    ChainActive --> ChainActive: angle event, count request
    ChainActive --> ChainActive: NeoMo task dequeues next pending
    ChainActive --> Idle: FIFO empty and no counted request
```
*The pre-task state machine: while a chain runs, new angle events are only counted; the monitoring task at the chain's end drains them.*

##### End of a chain
Each of SyncFirst, SyncIni, SyncS0 and SyncS1 ends with `ChainTask` to its
`NeoTask_C0_Q1_NeoMo_Sync<…>_Task`, which runs the scheduler again: dequeue the next pending task,
or, if nothing is pending, re-arm the pre-task path. So at most one sync chain runs at a
time, and requests that arrive meanwhile are served in order.

##### Sample time and supervision
32 of the 97 task bodies — raster and sync tasks alike — start with a sample-time
*push* and end with a *pop* from `NeoESC/NeoESC_Stack` (note 10). Processes that integrate or differentiate read the time
step from the top of this stack, so the same code works in a 10 ms task and in a
segment task with a speed-dependent interval. The sync tasks push several segment and
part-segment times. Supervision runnables in the sync tasks measure their runtime
against the segment deadline and compute a sync-task load (to verify thresholds and
reactions).

> [!TIP]
> If a segment task is "lost" at high speed, look for the stored error number of the
> task link and the sync-task load, not for an OS error: the activation was never made.

#### 3. Worked Example
Take a four-cylinder engine as an example: at 6,000 rpm it has a segment every 5 ms (180° at 100 rev/s). With
priority 11, SyncS0 has the core-0 tasks `NeoTask_C0_C1_2ms` (12), `NeoTask_C0_C1_NeoMo` and
`NeoTask_RailP_AdcSync` (13) and `NeoTask_C0_C1_1ms` (14) above it, so its response time
includes their load. If its chain takes longer than one segment, the next
segment's request is counted and served late; if a task is still not suspended when its
turn comes, that segment is dropped and recorded.

#### 4. Elsewhere
| Design | Reference package | Alternative |
|--------|-------------------|-------------|
| Angle to task | SW interrupt → pre-task → RTE trigger | Cat 2 crank ISR calls `ActivateTask` directly |
| Overload | count, queue, drop with error number | activation limit > 1 (queue in OS) |
| Time base for code | sample-time stack | pass `dT` as argument or global per task |

**Related**
- [10 Generated task bodies](10_generated_task_bodies.md) · [13 Init, shutdown and special tasks](13_init_shutdown_and_special_tasks.md) · [14 Runtime and stack measurement](14_runtime_and_stack_measurement.md)
- [Application supervisor packages](../../18_Package-Atlas/01_Application-Supervisor/README.md)
- General: [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
