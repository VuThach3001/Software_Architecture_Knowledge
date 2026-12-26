---
id: os-fundamentals-n-01-tasks-scheduling-and-preemption
title: "Tasks, scheduling and preemption"
kind: concept
packages: [NeoOs, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "1, 2.1, 4.3, 7.1.1, 7.7.2.1, 7.9.2, 10.2.31" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsTask, OsTaskPriority, OsTaskSchedule, OsTaskActivation, OsEvent] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen", symbols: [TASK, TerminateTask] }
status: reviewed
---

# Cornell Notes

## Topic: Tasks, scheduling and preemption

### Cue Column
- How do a process, a thread and an OSEK/AUTOSAR task differ?
- Which states can a basic task be in, and which state does only an extended task have?
- What does "fixed-priority preemptive" scheduling decide, and what does it leave to the designer?
- What happens to two ready tasks of the same priority on one core?
- When does a non-preemptive task give up the CPU?
- Why do six cores not mean one global scheduler?
- What does an activation limit of 1 mean when a periodic task overruns?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
    [*] --> SUSPENDED
    SUSPENDED --> READY: activate
    READY --> RUNNING: start (highest priority ready)
    RUNNING --> READY: preempt
    RUNNING --> SUSPENDED: terminate
    RUNNING --> WAITING: wait for event (extended task only)
    WAITING --> READY: release (event set)
```
*The task state model of OSEK and AUTOSAR OS. A basic task only uses the top three states; the WAITING state belongs to extended tasks.*

**Process, thread, task.** In a general-purpose OS such as Linux, a *process* owns an address
space and resources, and *threads* are the units of execution inside it that share that space.
An embedded OS of the OSEK family has neither: it has **tasks**, objects that execute code and
that the OS switches between (SWS_OS 2.1), all linked into one program image. What a task owns is a *context*: the
CPU registers, the program counter and a stack. Memory separation, where it exists, comes later
and per group of tasks (OS-Applications and memory protection, scalability classes 3 and 4;
see [note 03](03_static_vs_dynamic_os.md)). In AUTOSAR, application code never forms a task by
itself: the system configuration maps the *runnables* of software components to tasks, and a
component runs only as runnables inside task bodies (SWS_OS 4.3).

**Basic and extended tasks.** SWS_OS 2.1 defines a *basic task* as one that cannot block by
itself and an *extended task* as one that may wait for OS events. A basic task therefore runs
to completion each time it is started: activated, it becomes READY; the scheduler starts it;
it may be preempted back to READY; it ends with `TerminateTask` and returns to SUSPENDED. Only an
extended task can enter WAITING and come back when an event is set. The state names and
transitions are the ones of the time-protection figure in SWS_OS 7.7.2.1, which inherits them
from OSEK OS (ISO 17356-3).

**Fixed-priority scheduling.** SWS_OS 1 classifies the AUTOSAR OS as a statically configured OS
with a priority-based scheduling policy, and 7.1.1 names fixed priority-based scheduling as one
of the OSEK features it keeps. The rule is short: on each core, the ready task with the highest
priority runs. Priorities are relative numbers; zero is the lowest and larger means more urgent
(`OsTaskPriority`, SWS_OS 10.2.31). The scheduler never changes a configured priority on its
own; the one exception is the resource ceiling of [note 02](02_priority_inversion_and_ceiling.md).
Choosing the priorities is the designer's job, and the classic recipe — shorter period, higher
priority (rate-monotonic, Liu and Layland, 1973) — is the subject of
[RTOS basics](../../03_RTOS/01_RTOS-Basics/README.md).

Two tie rules matter in practice. Tasks of the same priority on the same core run in the order
in which they were activated (SWS_OS 7.9.2): first in, first out, with no time slicing (OSEK OS
has none). And on a multicore ECU each core schedules on its own: tasks are bound to a core,
never migrate, and a low-priority task on one core may run at the same time as a high-priority
task on another (SWS_OS 7.9.2).

**Preemption.** `OsTaskSchedule` makes a task `FULL` (preemptable) or `NON` (not preemptable)
(SWS_OS 10.2.31). A full-preemptive task loses the CPU as soon as a higher-priority task becomes
ready. A non-preemptive task keeps it until a *rescheduling point*: it terminates, chains
another task, calls `Schedule()` or, if extended, waits (OSEK OS, ISO 17356-3). Interrupts still
preempt it: OSEK and AUTOSAR place every interrupt above every task (SWS_OS 7.1.1). A system
that mixes both kinds is called *mixed preemptive*.

```mermaid
sequenceDiagram
    participant L as Low task
    participant K as OS kernel
    participant H as High task
    Note over L: running
    K->>K: timer interrupt, activate High
    K->>L: save context (registers, stack pointer)
    K->>H: restore context, start
    Note over H: runs to TerminateTask
    H->>K: TerminateTask
    K->>L: restore context, resume
```
*A preemption is two context switches: the kernel saves the low task's registers, runs the high task to completion, then restores the low task exactly where it stopped.*

**Activation limit.** `OsTaskActivation` sets how many activation requests a task may queue
(SWS_OS 10.2.31). With 1, an activation that arrives while the task is still READY or RUNNING
is refused: OSEK's `ActivateTask` returns `E_OS_LIMIT` and the error hook sees it. A periodic
task that overruns therefore loses a period without anything stopping, unless someone watches
the error hook.

<details>
<summary>OSEK conformance classes (public OSEK OS 2.2.3 / ISO 17356-3)</summary>

| Class | Task types | Several activations of a basic task | Several tasks per priority |
|---|---|---|---|
| BCC1 | basic only | no | no |
| BCC2 | basic only | yes | yes |
| ECC1 | basic and extended | no | no |
| ECC2 | basic and extended | yes (basic tasks; to verify for extended) | yes |

SWS_OS 7.11 keeps all four classes inside every AUTOSAR scalability class.

</details>

#### 2. In the Reference Package

| Fact | Where |
|---|---|
| The tasks are basic tasks: they never wait for an `OsEvent`, so none enters WAITING | `NeoConf/NeoOs/Os/Os_EcucValues.arxml` |
| Most tasks are `FULL`; a few short init and event tasks are `NON` | same file, `OsTaskSchedule` |
| Background and init tasks have priority 0, the lowest; the shutdown tasks are above every raster | `OsTaskPriority` |
| The activation limit is 1 for most tasks; event-driven tasks can have more, because events come in bursts | `OsTaskActivation` |
| Several tasks may share a priority on one core, e.g. two tasks of the same raster in different partitions | `OsTaskPriority` |
| Each body is a generated `TASK(<name>)` function that calls its runnables in order and ends with `TerminateTask()` | `_neogen/neobuild/filegroup/src_files/rtegen/<task>.c` |

Basic tasks only, with queued activations and shared priorities, is BCC2 in OSEK terms (my
reading; the configuration names no class). An invented training project with counts and priorities is in
[02 OS configuration values](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md). How the names encode core and partition, which
priority each raster gets, and how slower runnables ride inside faster tasks is covered in the
ECU notes [04 Task naming](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/04_task_naming_core_partition_raster.md),
[07 Processes and rasters](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)
and [11 Rate division inside a task](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/11_rate_division_inside_a_task.md).

#### 3. Worked Example
One core, two basic tasks. Low (priority 1) is activated at 0 ms and needs 4 ms of CPU; High
(priority 3) is activated at 1 ms and needs 1 ms.

```mermaid
gantt
    title Same two tasks, Low full-preemptive (top) or non-preemptive (bottom)
    dateFormat x
    axisFormat %L
    section Low FULL
    Low runs        :a1, 0, 1
    High runs       :crit, a2, 1, 2
    Low resumes     :a3, 2, 5
    section Low NON
    Low runs        :b1, 0, 4
    High runs       :crit, b2, 4, 5
```
*Both schedules end at 5 ms; what changes is who waits. Preemption gives High a response time of 1 ms, non-preemption 4 ms.*

With `FULL`, High starts at 1 ms and ends at 2 ms: response time 1 ms. With `NON`, High waits for
Low to terminate at 4 ms and ends at 5 ms: response time 5 ms − 1 ms = 4 ms from activation to
end, of which 3 ms are blocking. Low itself ends at 5 ms or at 4 ms. A
non-preemptive low task costs every higher task up to its full run time, which is why only short
start-up and helper tasks are usually made `NON`.

#### 4. Elsewhere

| | AUTOSAR / OSEK OS | FreeRTOS | Zephyr | Linux |
|---|---|---|---|---|
| Unit | task | task | thread | thread inside a process |
| Blocked state | WAITING (extended tasks only) | Blocked, Suspended | pending, suspended, sleeping | sleeping states |
| Preemption switch | per task, `FULL` or `NON` | whole kernel, `configUSE_PREEMPTION` | per thread: negative priority means cooperative | `SCHED_FIFO`/`SCHED_RR` real-time classes preempt normal threads |
| Same priority | FIFO by activation, no slicing | round-robin time slicing by default | FIFO, optional time slicing | `SCHED_RR` slices, `SCHED_FIFO` does not |
| Priority change by the OS | only the resource ceiling | mutex priority inheritance | mutex priority inheritance | priority inheritance on PI mutexes |

The rows for FreeRTOS, Zephyr and Linux come from their public documentation (to verify per
version). The big difference is the default: a general-purpose kernel shares the CPU fairly
among equals, while OSEK/AUTOSAR always runs the most urgent ready task and leaves fairness to
the configuration.

**Related**
- [02 Priority inversion and ceiling](02_priority_inversion_and_ceiling.md) · [03 Static vs dynamic OS](03_static_vs_dynamic_os.md)
- [RTOS basics](../../03_RTOS/01_RTOS-Basics/README.md) — rate-monotonic priorities and response times · [RTA-OS](../../03_RTOS/11_RTAOS/README.md) — the OS standard in depth
- Specific side: [07 Processes and rasters](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
