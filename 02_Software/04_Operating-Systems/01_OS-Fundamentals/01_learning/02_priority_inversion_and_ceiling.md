---
id: os-fundamentals-n-02-priority-inversion-and-ceiling
title: "Priority inversion and the priority ceiling"
kind: concept
packages: [NeoOs, NeoConf, Rte, NeoBswLib, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "4.5.3, 7.1.2.1, 7.7.2.1, 7.9.22, 7.9.29, 7.9.30, 10.2.20, 10.2.22, 10.2.30, 10.2.31, 12.7" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsResource, NeoRes_COOP_ASW0, NeoRes_COOP_ASW5, OsUseResScheduler] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C0_Q1_1000ms.c", symbols: [Schedule] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte_Lib.c", symbols: [Rte_WriteQueue_GetProtection, Rte_RealGetResource] }
    - { package: NeoConf, path: "NeoConf/Rte/Rte/Rte_UserCfg.h", symbols: [RTE_RESOURCE_IMPL] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Lock.h", symbols: [neo_BswSrv_GetLockCommon, neo_BswSrv_SuspendCoreLocalInt] }
    - { package: NeoConf, path: "NeoConf/NeoComPtc/CanTp/CanTp_Cfg_SchM.h", symbols: [SchM_Enter_CanTp_EXCLUSIVE_AREA] }
status: draft
---

# Cornell Notes

## Topic: Priority inversion and the priority ceiling

### Cue Column
- What is priority inversion, and when does it become unbounded?
- How do priority inheritance and the priority ceiling differ in what they change, and when?
- How is the ceiling of an OSEK/AUTOSAR resource found, and why can it be computed offline?
- Why can a task under the immediate ceiling be blocked at most once?
- What is an internal resource, and what does `Schedule()` do inside a task that holds one?
- Why does the ceiling fail between cores, and what replaces it?

### Notes Section

#### 1. Essence

![Two timelines of the same three tasks: with a plain lock the medium task delays the high one for 3 extra units; under the immediate ceiling the high task waits only for the low task's critical section](assets/02_priority_inversion_and_ceiling-inversion-vs-ceiling.svg)
*Top: the classic inversion, where M, which needs no lock, keeps H waiting. Bottom: the same work under the immediate priority ceiling; H is blocked once, by one critical section of L, and finishes 3 units earlier.*

**The problem.** A high-priority task H and a low-priority task L share data guarded by a lock.
If L holds the lock when H needs it, H must wait: that is *bounded* inversion, as long as L's
critical section. It becomes *unbounded* when a medium task M, which does not need the lock,
preempts L: now H waits for M too, for as long as M and any other medium work keep running. The
textbook case is NASA's Mars Pathfinder lander in 1997, whose VxWorks system reset repeatedly
until priority inheritance was switched on for the mutex in question (public post-mission
accounts; to verify in detail).

**Three families of remedies**, described by Sha, Rajkumar and Lehoczky (1990) for the protocols:

| Remedy | What it does | Blocking of H | Deadlock between locks |
|---|---|---|---|
| Disable interrupts or preemption | Nobody can run during the critical section | Up to the longest such section anywhere | Impossible on one core |
| Priority inheritance | L inherits H's priority *when* H blocks on L's lock | Chains possible: several sections | Still possible |
| Immediate priority ceiling | L runs at the lock's ceiling *as soon as* it takes the lock | At most one section, before H starts | Impossible on one core |

The immediate variant is also called the *highest locker* protocol. Its properties on one
core — a task is blocked at most once, before it starts, and resource deadlocks cannot happen —
are classic results for ceiling protocols (Sha et al. 1990; Baker's stack resource policy, 1991;
to verify for the immediate variant in a textbook such as Burns and Wellings).

**OSEK and AUTOSAR use the immediate ceiling.** `GetResource` raises the calling task to the
resource's *ceiling*: the highest priority of all tasks (and category 2 ISRs) configured to use
it (OSEK OS, ISO 17356-3). The ceiling protocol temporarily changes the task's priority (SWS_OS 7.9.22). Because the
set of users is configuration (`OsTaskResourceRef`), the generator computes every ceiling
offline; nothing is decided at run time. Locks must be released in strict last-in-first-out
order; a wrong order makes `ReleaseResource` return `E_OS_NOFUNC` (SWS_Os_00801).

```mermaid
sequenceDiagram
    participant L as Low task, priority 1
    participant K as OS kernel
    participant H as High task, priority 5
    L->>K: GetResource(R), ceiling of R = 5
    Note over L: runs at priority 5
    K-->>K: High activated, stays READY
    L->>K: ReleaseResource(R)
    Note over L: back to priority 1
    K->>H: start High at once
    H->>K: GetResource(R) succeeds, R is free
```
*Under the ceiling H never finds R taken: by the time H can start, L has already released it.*

**Kinds of resource** (`OsResourceProperty`, SWS_OS 10.2.22): `STANDARD` is the explicit lock
above; `LINKED` is a second name for an existing resource; `INTERNAL` is taken automatically when
the task starts and released when it terminates, waits or calls `Schedule()` (OSEK OS,
ISO 17356-3). Tasks sharing an internal
resource form a *cooperative group*: inside the group nobody preempts anybody, while tasks above
the group's ceiling still preempt it. A `NON` task may not have internal resources
(SWS_OS 10.2.31). OSEK's built-in `RES_SCHEDULER`, always present at the top task priority, is
in AUTOSAR an ordinary resource: `OsUseResScheduler` says whether it is used, and legacy code
needs it configured like any other resource (SWS_OS 7.1.2.1, 10.2.20, 12.7).

**Across cores the ceiling fails.** Priorities are local to a core, so raising a priority on core
0 does nothing to a task on core 1 (SWS_OS 7.9.22). The generator must reject a resource used
from two cores (SWS_OS 7.9.30, OS662; 4.5.3). Cross-core mutual exclusion uses **spinlocks**:
busy-waiting on an atomic lock variable (SWS_OS 7.9.29). Spinlocks bring two deadlocks of their
own — a task spinning on a lock that a preempted task on the same core holds, and two cores
taking two locks in opposite order. AUTOSAR counters them by refusing same-core use, by a
configured nesting order (`OsSpinlockSuccessor`) and by a lock method that can suspend interrupts
while the lock is held (`OsSpinlockLockMethod`, SWS_OS 10.2.30).

```mermaid
flowchart LR
    Q{"Who else touches the data?"}
    Q -->|"an ISR on this core"| I["Suspend interrupts, short"]
    Q -->|"tasks on this core"| R["Resource with ceiling"]
    Q -->|"a whole group of tasks"| G["Internal resource: cooperative group"]
    Q -->|"another core"| S["Spinlock, usually with interrupts suspended"]
    classDef os fill:#e0e0e0,stroke:#666
    class Q,I,R,G,S os
```
*Pick the cheapest mechanism that covers every user of the data.*

Timing protection completes the picture: SWS_OS 7.7.2.1 names blocking by lower-priority tasks
holding resources or locking interrupts as one of three factors behind missed deadlines, and
bounds it with a configured *lock budget* (scalability classes 2 and 4).

#### 2. In the Reference Package

- **14 resources** in `NeoConf/NeoOs/Os/Os_EcucValues.arxml`: twelve `STANDARD` ones, one per
  OS-Application (`RTE_RESOURCE_OS_APP_<OsApplication>`), and two `INTERNAL` ones,
  `NeoRes_COOP_ASW0` (seven tasks of core 0, priorities 0 to 5: the 20, 50, 100, 200 and
  1000 ms tasks and two DSM tasks) and `NeoRes_COOP_ASW5` (the
  20, 100 and 1000 ms tasks of core 5). `OsUseResScheduler` is false.
- **Rescheduling points.** The generated bodies of the group members below the group's ceiling
  call `Schedule()` between runnables: 87 times in `NeoTask_C0_Q1_1000ms.c`, 595 times in
  `NeoTask_C0_Q1_100ms.c` (in `_neogen/neobuild/filegroup/src_files/rtegen`). The 20 ms tasks, which carry
  the group's top priority, have none, since no group member could use the gap.
- **The RTE mostly avoids the OS resource.** `NeoConf/Rte/Rte/Rte_UserCfg.h` maps the RTE's
  protection to a core-local interrupt lock. Only queue writes whose notification activates a
  task or sets an event take the OS-Application's resource (`Rte_WriteQueue_GetProtection` in `Rte_Lib.c`), and a
  nesting counter makes sure `GetResource` is called only for the outermost lock.
- **No OS spinlocks** are configured. BSW exclusive areas use library locks instead: for example
  the CanTp exclusive area in `NeoConf/NeoComPtc/CanTp/CanTp_Cfg_SchM.h` enters and leaves the common
  spinlock of `NeoBswLib/neo_BswSrv/neo_BswSrv_Lock.h`, which falls back to the core-local
  interrupt lock in a single-core build.

How the cooperative groups show up in the generated dispatch tables and the schedule report is
in [02 OS configuration values](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md);
which tasks run at which priority in
[04 Task naming](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/04_task_naming_core_partition_raster.md).

#### 3. Worked Example
One core. Tasks A (priority 6), B (4) and C (2). Resource R is used by A and C, so its ceiling is
6. C takes R for 0.3 ms; A needs 0.5 ms; B needs 2 ms and never takes R.

C takes R at t = 0 and runs at 6. At 0.1 ms B and A become ready: neither can start. At 0.3 ms C
releases R and drops back to 2; A (6) starts at once and ends at 0.8 ms, then B runs until
2.8 ms, then C finishes. A's blocking is 0.2 ms — less than one critical section of C (0.3 ms),
however long B is. With a plain lock, B could have preempted C, and A's wait would have grown by
B's 2 ms.

> [!TIP]
> To find a ceiling, list every task and category 2 ISR that may take the resource and take the
> highest priority among them. Adding one more user can only raise it.

#### 4. Elsewhere

| OS | Lock type | Protocol |
|---|---|---|
| AUTOSAR / OSEK OS | resource, internal resource; spinlock across cores | immediate ceiling, computed offline |
| FreeRTOS | mutex (`xSemaphoreCreateMutex`) | priority inheritance; plain semaphores have none |
| Zephyr | `k_mutex` | priority inheritance |
| Linux / POSIX | `pthread_mutex` | `PTHREAD_PRIO_INHERIT` or `PTHREAD_PRIO_PROTECT` (ceiling) via `pthread_mutexattr_setprotocol` |

Inheritance needs no configuration, which suits systems that create tasks at run time; the
ceiling needs the complete list of users in advance, which only a static OS has
([note 03](03_static_vs_dynamic_os.md)). The rows outside AUTOSAR come from public
documentation (to verify per version).

**Related**
- [01 Tasks, scheduling and preemption](01_tasks_scheduling_and_preemption.md) · [03 Static vs dynamic OS](03_static_vs_dynamic_os.md)
- [RTA-OS](../../03_RTOS/11_RTAOS/README.md) — resources and spinlocks in the OS standard · [AUTOSAR timing and multicore](../../../19_AUTOSAR/18_Timing-and-Multicore/README.md)
- Specific side: [Multicore and variants](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/14_Multicore-and-Variants/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
