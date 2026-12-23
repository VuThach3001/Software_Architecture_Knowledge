---
id: rtos-basics-n-01-rtos-objects
title: "RTOS objects: tasks, ISRs, events, resources, counters and alarms"
kind: concept
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "2.1, 7.1.1, 7.1.2, 7.3.1, 7.7, 7.9.22, 7.9.27, 7.9.29, 10.2.14, 10.2.17, 10.2.22, 10.2.31" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.1" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsTask, OsIsr, OsResource, OsCounter, OsAlarm, OsScheduleTable, NeoRes_COOP_ASW0] }
status: reviewed
---

# Cornell Notes

## Topic: RTOS objects: tasks, ISRs, events, resources, counters and alarms

### Cue Column
- What is the difference between a basic and an extended task, and which state does only one of them have?
- What three properties does the OS configuration give every task?
- Why can a category 2 ISR call OS services and a category 1 ISR not?
- What does an internal resource do that a standard resource does not?
- How do a hardware timer, a counter, an alarm and a schedule table fit together?
- Why are all objects of an OSEK or AUTOSAR OS created at configuration time?
- How do you count the tasks, ISRs, resources, counters and alarms of a project?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
    [*] --> SUSPENDED
    SUSPENDED --> READY: activate
    READY --> RUNNING: start, highest priority ready
    RUNNING --> READY: preempt
    RUNNING --> SUSPENDED: terminate
    RUNNING --> WAITING: wait for event, extended task only
    WAITING --> READY: release, event set
```
*The task state machine of OSEK OS, which AUTOSAR OS keeps. A basic task only knows the first three states; an extended task can also block in WAITING until an event is set.*

**What an RTOS is made of.** A real-time operating system runs several jobs on one
processor so that each meets its timing. It does this with a small set of **objects**:
things that execute (tasks, interrupt routines), things that synchronise (events,
resources) and things that measure time (counters, alarms, schedule tables). AUTOSAR
Classic does not invent a new kernel. It bases its OS on OSEK/VDX OS, standardised as
ISO 17356-3, because that kernel offers fixed-priority scheduling, interrupt handling
with interrupts above all tasks, and start-up and shutdown interfaces, and has been
proven in vehicles (SWS_OS 7.1.1). The OS must keep the OSEK API backward compatible
(SWS_Os_00001, SWS_OS 7.1.2).

**Tasks.** SWS_OS defines a task as the object that executes user code and is managed by
the OS, and names two kinds: a *basic* task cannot block by itself, an *extended* task can
wait for events (SWS_OS 2.1). The configuration gives each task three properties
(SWS_OS 10.2.31):

| Property | Parameter | Meaning |
|---|---|---|
| Priority | `OsTaskPriority` | relative order only; 0 is the lowest, larger values are higher |
| Activation limit | `OsTaskActivation` | how many activation requests may be queued; 1 means one at a time |
| Preemptability | `OsTaskSchedule` | `FULL`: may be preempted; `NON`: runs to its end or to a scheduling point |

An activation beyond the limit is refused; OSEK reports it with `E_OS_LIMIT` (OSEK/VDX OS
2.2.3, public). OSEK also groups kernels into conformance classes: BCC1 and BCC2 for
basic tasks only, ECC1 and ECC2 with extended tasks; the "2" classes allow more than one
activation and several tasks per priority (OSEK/VDX OS 2.2.3, to verify the exact class
limits).

**Interrupt service routines.** An ISR is configured as category 1 or category 2
(`OsIsrCategory`, SWS_OS 10.2.17). A category 2 ISR is framed by the OS, so it may call
OS services, for example to activate a task. A category 1 ISR bypasses the OS: the OS is
not aware it runs, so it cannot be protected or supervised (SWS_OS 7.7, 7.7.2.1). Every
ISR has a higher priority than every task (SWS_OS 7.1.1).

**Events.** An event belongs to an extended task. Another task or ISR sets it; the owner
waits for it, and a set event moves the owner from WAITING to READY (SWS_OS 2.1;
`OsEvent`, SWS_OS 10.2.14). Basic tasks need none.

**Resources.** A resource coordinates access to something shared: data, a program
sequence, hardware, or the scheduler itself (`OsResource`, SWS_OS 10.2.22). `GetResource`
uses the priority ceiling protocol: while the resource is held, the holder runs at the
ceiling priority of all users, so no other user can start (SWS_OS 7.9.22). The protocol
works only on one core, because priorities are local to a core (SWS_OS 7.9.22); across
cores a spinlock is needed (SWS_OS 7.9.29). `OsResourceProperty` has three values: `STANDARD`, `INTERNAL`
(taken automatically while a task runs, so a group of tasks cannot preempt each other) and
`LINKED` (a second name for an existing resource). Why ceilings matter — priority
inversion — is the subject of [OS fundamentals](../../../01_OS-Fundamentals/README.md).

```mermaid
flowchart LR
    HW["hardware timer"] --> HC["hardware counter"]
    SW["IncrementCounter call"] --> SC["software counter"]
    HC --> AL["alarm"]
    SC --> AL
    HC --> ST["schedule table: expiry points at offsets"]
    AL -->|"activate task, set event, increment counter"| T["task"]
    ST -->|"activate task, set event"| T
    classDef os fill:#e0e0e0,stroke:#333
    classDef app fill:#cfe8ff,stroke:#333
    class HW,HC,SW,SC,AL,ST os
    class T app
```
*Time objects form a chain: a counter counts ticks, and an alarm or a schedule table turns a counter value into an action on a task.*

**Counters, alarms and schedule tables.** A *counter* registers a count in ticks; a
hardware counter is advanced by a peripheral, a software counter by `IncrementCounter`
(SWS_OS 2.1). An *alarm* is bound to a counter and on expiry activates a task, sets an
event, increments another counter or calls a callback; callbacks are allowed only in
scalability class 1 (SWS_OS 7.9.27; SWS_Os_00242 in 7.1.2.1). A *schedule table* packs a fixed set of
expiry points, each with an offset and actions, into one object driven by a counter. It
exists because keeping many separate alarms in step is hard (SWS_OS 7.3.1).

**Static by design.** Every object is declared in the configuration and generated
before the build; nothing is created at run time. The RTE relies on this: it writes the
task bodies, but the tasks, events, resources, alarms and schedule tables it uses must be
allocated in the OS configuration (SWS_RTE 4.2.2.1). The gain is a kernel whose memory and
worst-case behaviour are known before the ECU starts.

#### 2. In the Reference Package

All objects are containers in the project's OS values, `NeoConf/NeoOs/Os/Os_EcucValues.arxml`, so they can
be counted there. The counts in this table belong to an **invented** training project, the same as in
[OS configuration values](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md):

| Object | Count (invented) | Detail |
|---|---|---|
| Tasks | 21 | all basic, because the file has no `OsEvent`; 18 `FULL`, 3 `NON` |
| ISRs | 15 | 5 category 1, 10 category 2 |
| Resources | 5 | 4 `STANDARD`, one per OS-Application (`RTE_RESOURCE_OS_APP_<application>`); 1 `INTERNAL` (`NeoRes_COOP_ASW0`) |
| Counters | 3 | 2 hardware with 1 ns ticks (`SystemTimer`, `AlarmTimer`), 1 software for the RTE |
| Alarms | 2 | an action is, for example, a task activation |
| Schedule tables | 2 | the main one is 10 ms long and repeating, driven by `SystemTimer` |

Most tasks have an activation limit of 1. Tasks that are activated by events, such as the
engine-synchronous pre-task, can queue more. The internal resource `NeoRes_COOP_ASW0` is shared
by the slow rasters of one core, so these tasks never
preempt each other. Deeper: [processes and rasters](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)
and [engine-synchronous tasks](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md).

#### 3. Worked Example

A self-written OSEK-style pair: a 10 ms basic task and a lower task share a buffer.

```c
TASK(Ctl_10ms)                 /* basic task, priority 8, FULL */
{
    GetResource(Res_Buf);      /* runs at the ceiling of Res_Buf now */
    Buf_Copy(&snapshot);       /* short critical section */
    ReleaseResource(Res_Buf);
    Ctl_Run(&snapshot);
    TerminateTask();           /* back to SUSPENDED */
}
TASK(Log_100ms)                /* priority 3, also uses Res_Buf */
{
    GetResource(Res_Buf);      /* Ctl_10ms cannot start while held */
    Buf_Append(&log);
    ReleaseResource(Res_Buf);
    TerminateTask();
}
```

If `Ctl_10ms` is activated while `Log_100ms` holds `Res_Buf`, it waits only for the rest of
that short critical section, never for unrelated middle-priority tasks.

#### 4. Elsewhere

| Need | OSEK / AUTOSAR OS | FreeRTOS | Zephyr | Linux (POSIX) |
|---|---|---|---|---|
| Unit of execution | task, static | task, created at run time (static option) | thread | thread, `SCHED_FIFO` |
| Block for a signal | event, extended task only | task notification, event group | `k_event`, `k_sem` | condition variable |
| Mutual exclusion | resource, priority ceiling | mutex, priority inheritance | `k_mutex`, priority inheritance | mutex, `PTHREAD_PRIO_INHERIT` |
| Time base | counter, alarm, schedule table | tick, software timer | `k_timer` | `timer_create`, `clock_nanosleep` |
| Data passing | RTE or IOC, not the kernel | queue | `k_msgq` | message queue, pipe |

The general-purpose kernels create objects at run time and offer queues in the kernel;
OSEK and AUTOSAR keep the kernel small and static and leave data passing to the RTE.

**Related**
- [02 Rate monotonic and rasters](02_rate_monotonic_and_rasters.md) · [03 Timing and response time](03_timing_and_response_time.md)
- General: [OS fundamentals](../../../01_OS-Fundamentals/README.md) · [RTA-OS](../../11_RTAOS/README.md) · [AUTOSAR RTE](../../../../19_AUTOSAR/04_RTE/README.md)
- Specific: [OS configuration values](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md) · [Rate division inside a task](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/11_rate_division_inside_a_task.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
