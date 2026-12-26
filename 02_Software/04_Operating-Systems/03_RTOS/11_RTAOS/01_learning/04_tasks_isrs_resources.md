---
id: rtaos-n-04-tasks-isrs-resources
title: Tasks, ISRs and resources
kind: concept
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "4.5.3, 7.1.1, 7.1.2.1, 7.7, 7.7.3.2, 7.7.3.3, 7.9.2, 7.9.22, 7.11, 10.2.17, 10.2.22, 10.2.31" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsTaskSchedule, OsTaskActivation, OsIsrCategory, OsResourceProperty, OsUseResScheduler, NeoRes_COOP_ASW0] }
status: reviewed
---

# Cornell Notes

## Topic: Tasks, ISRs and resources

### Cue Column
- What are the states of a basic task, and which state does an extended task add?
- What do the four OSEK conformance classes allow?
- What is the difference between a full-preemptive and a non-preemptive task?
- Why can a category 1 ISR be faster than a category 2 ISR, and what can it not do?
- How does the OSEK priority ceiling protocol prevent both priority inversion and deadlock?
- Why do resources not work across cores?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
    [*] --> SUSPENDED
    SUSPENDED --> READY: activate
    READY --> RUNNING: start (highest priority)
    RUNNING --> READY: preempt
    RUNNING --> SUSPENDED: terminate
    RUNNING --> WAITING: wait for event (extended task only)
    WAITING --> READY: event set
```
*A basic task only moves between suspended, ready and running; an extended task can also wait for an event.*

**Tasks** (ISO 17356-3, kept by SWS_OS 7.1). A task is a function the scheduler starts. A
**basic task** runs to its end and calls `TerminateTask` or `ChainTask`; it cannot block. An
**extended task** may call `WaitEvent` and sleep in the *waiting* state until another task or
ISR calls `SetEvent`. OSEK groups systems into four **conformance classes**: BCC1 (basic tasks,
one activation, one task per priority), BCC2 (adds queued activations and several tasks per
priority), ECC1 and ECC2 (the same with extended tasks) — OSEK/VDX OS 2.2.3, public knowledge.
SWS_OS Table 4 (7.11) requires all OSEK conformance classes in every scalability class.
In AUTOSAR the limit on queued activations is `OsTaskActivation`, and a task that returns
without terminating is terminated by the OS, which reports `E_OS_MISSINGEND` to the error hook
(SWS_Os_00052, 00069).

**Scheduling.** The ready task with the highest priority runs (SWS_OS 7.1.1). Tasks of equal
priority on the same core run in the order they were activated (SWS_OS 7.9.2). Each task is
either **full-preemptive** (`OsTaskSchedule = FULL`), so a higher-priority task takes the CPU
at once, or **non-preemptive** (`NON`), so the switch waits until the task ends or calls
`Schedule()`. Non-preemptive tasks avoid locking but add blocking time for every task above
them.

**ISRs** (SWS_OS 7.7, 10.2.17). Interrupts always have higher priority than tasks.

| | Category 1 | Category 2 |
|---|---|---|
| Framed by the OS | No: the handler is the vector | Yes: the OS wrapper saves context and can reschedule on exit |
| OS services | Only the six interrupt disable/enable and suspend/resume services (SWS_OS 7.7.3.2, Tab. 1) | Activate tasks, set events, get resources … |
| Protection | None; with OS-Applications they must be trusted (SWS_OS 7.7) | Timing and memory protection possible |
| Use | Very fast or very early handlers, traps | Ordinary drivers |

**Resources and the priority ceiling.** A resource protects data shared by tasks and ISRs.
OSEK uses the *immediate priority ceiling* protocol: each resource has a ceiling equal to the
highest priority of any task (or ISR) that uses it, and `GetResource` raises the caller to that
ceiling at once (OSEK/VDX OS 2.2.3, public knowledge; the ceiling idea goes back to Sha,
Rajkumar and Lehoczky, 1990).
Three effects follow:

- no task that could also want the resource can start while it is held, so a resource never
  has to be *waited for*;
- priority inversion is bounded to one critical section of one lower task;
- two resources cannot deadlock, because the holder already runs above every competitor.

Resources must be released in LIFO order, together with spinlocks; out of order,
`ReleaseResource` returns `E_OS_NOFUNC` (SWS_Os_00801). AUTOSAR has three resource kinds
(`OsResourceProperty`, 10.2.22): **standard**; **linked**, a second name for an existing
resource; and **internal**, taken automatically while the task runs. Tasks that share one
internal resource cannot preempt each other — a *cooperative group*. OSEK's `RES_SCHEDULER`, which
blocks all task switching, is no longer created automatically: a project may configure it as
an ordinary resource (SWS_OS 7.1.2.1, `OsUseResScheduler`).

> [!WARNING]
> Priorities are per core. Raising a task to a ceiling on core X does not stop a task on
> core Y, so resources only work between tasks of one core (SWS_OS 4.5.3, 7.9.22). Across
> cores you need spinlocks (note 07).

#### 2. In the Reference Package
Tasks and ISRs are in `NeoConf/NeoOs/Os/Os_EcucValues.arxml`. The numbers in this table belong to the **invented**
training project of the ECU note [OS configuration values](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md):

| Object | Values |
|---|---|
| 21 tasks | all basic (no `OsEvent`); 18 `FULL`, 3 `NON`; 19 allow one activation, 2 allow two |
| Priorities | 0 (init, background) to 12 (shutdown); tasks of the same raster share a priority across cores |
| 15 ISRs | 10 `CATEGORY_2`, 5 `CATEGORY_1` |
| 5 resources | 4 `STANDARD` (one RTE resource per OS-Application), 1 `INTERNAL` (`NeoRes_COOP_ASW0`) |

In OSEK terms this is a basic-task system with queued activations and shared priorities, which
matches BCC2. The reference package has the same structure (my reading). An internal resource makes the slow
application rasters of one core cooperative within their group. The meaning of each priority and the special
tasks are in
[Task naming](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/04_task_naming_core_partition_raster.md)
and [Init, shutdown and special tasks](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/13_init_shutdown_and_special_tasks.md);
how the ISRs are layered on the interrupt controller is in
[Target port layer](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/06_target_port_layer.md).

#### 3. Worked Example
Three tasks on one core: `Log` (priority 2), `Ctrl` (5) and `Diag` (8). `Log` and `Ctrl` share
resource `Buf`; `Diag` does not use it. The ceiling of `Buf` is max(2, 5) = **5**.

```mermaid
sequenceDiagram
    participant L as Log (2)
    participant C as Ctrl (5)
    participant D as Diag (8)
    L->>L: GetResource(Buf): runs at 5
    Note over C: activated, but 5 is not above 5: stays ready
    Note over D: activated: 8 > 5, preempts
    D->>D: runs and terminates
    L->>L: ReleaseResource(Buf): back to 2
    C->>C: now runs, takes Buf freely
```
*`Ctrl` waits for at most one critical section of `Log`; `Diag`, which never needs `Buf`, is not delayed at all.*

Without the ceiling, a medium task between 2 and 5 could preempt `Log` inside the critical
section and delay `Ctrl` for an unbounded time — the classic priority inversion.

#### 4. Elsewhere
| Kernel | Shared-data lock | Inversion control | Blocking task states |
|---|---|---|---|
| AUTOSAR / OSEK OS | Resource, immediate ceiling | Ceiling, set offline | Waiting only for events |
| FreeRTOS | Mutex | Priority inheritance | Blocked on queues, semaphores, delays |
| Zephyr | `k_mutex` | Priority inheritance | Pending on many kernel objects |
| Linux | futex-based mutex | PI futexes for real-time threads | Many sleep states |

Inheritance raises the holder only when someone actually waits, which suits dynamic systems;
the ceiling needs every user known in advance, which a static AUTOSAR configuration provides.

**Related**
- [02 Configuration objects](02_configuration_objects.md) · [05 Counters, alarms and schedule tables](05_counters_alarms_schedule_tables.md) · [07 Multicore and IOC](07_multicore_and_ioc.md)
- General: [OS fundamentals](../../../01_OS-Fundamentals/README.md) · [RTOS basics](../../01_RTOS-Basics/README.md) · [FreeRTOS](../../02_FreeRTOS/README.md)
- Specific side: [Task naming](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/04_task_naming_core_partition_raster.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
