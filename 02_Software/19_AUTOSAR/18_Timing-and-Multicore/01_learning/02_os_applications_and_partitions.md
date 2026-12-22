---
id: ar-timing-and-multicore-n-02-os-applications-and-partitions
title: OS applications and partitions
kind: concept
packages: [NeoOs, NeoConf, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.6.1, 7.6.2, 7.7.5, 7.9.1, 7.9.2, 7.9.3, 7.9.11, 7.9.22, 7.7.2, 7.9.25, 7.9.27, 7.9.28, 7.9.29, 7.9.30, 7.10.1, 7.10.2, 7.10.3, 8.4.4, 8.5.4.1, 10.2.9, 10.2.31" }
    - { release: R19-11, document: EXP_BSWDistributionGuide, section: "3.2.2" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsApplication, OsApplicationCoreRef, OsAppEcucPartitionRef, EcucPartition, OsNumberOfCores] }
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_PostProcess.pl", symbols: [GetSpinlock.c] }
    - { package: Rte, path: "_neogen/neobuild/module/rtegen/iocNeeds.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: OS applications and partitions

### Cue Column
- What is an OS-Application, and which objects belong to it?
- What may a trusted OS-Application do that a non-trusted one may not?
- How do an OS-Application and an `EcucPartition` relate?
- Through which states does an OS-Application go when it is terminated or restarted?
- Why are OS-Applications mandatory on a multicore ECU, even in scalability class 1?
- Which OS objects may be used across cores, and which may not?
- What does the IOC guarantee, and who normally calls it?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph C0["Core 0"]
        A1["OS-Application A: tasks, ISRs, counters, alarms, schedule tables"]
        A2["OS-Application B: tasks, ISRs"]
    end
    subgraph C1["Core 1"]
        A3["OS-Application C: tasks, ISRs, counters"]
    end
    P1["EcucPartition A"] -.->|"implemented by"| A1
    P2["EcucPartition B"] -.->|"implemented by"| A2
    P3["EcucPartition C"] -.->|"implemented by"| A3
    A1 <-->|"IOC"| A3
    A1 <-->|"IOC"| A2
    classDef os fill:#e0e0e0,stroke:#333
    classDef cfg fill:#fff3b0,stroke:#333
    class A1,A2,A3 os
    class P1,P2,P3 cfg
```
*An OS-Application is bound to exactly one core and implements one partition of the ECU configuration; data between OS-Applications goes through the IOC.*

**What it is.** An OS-Application is a set of OS objects — tasks, ISRs, counters, alarms,
schedule tables, hooks and trusted functions — that the OS treats as one unit (SWS_OS 7.6.1,
SWS_Os_00445). Once OS-Applications are used, every such object belongs to one of them. Objects
of the same OS-Application may use each other; access to another application's objects must be
granted in the configuration (SWS_Os_00448). Resources and spinlocks belong to no application,
but access to them is also granted explicitly.

**Trusted or not.** A *trusted* OS-Application may run privileged, with unrestricted memory and
API access and without enforced timing; a fault in it may leave shutdown as the only option. A
*non-trusted* one runs unprivileged with restricted memory and API access and enforced timing
(7.6.1). A trusted application may export *trusted functions*; `CallTrustedFunction()` is the
controlled door through which another application calls them (7.7.5). The OS itself is assumed
trusted.

**Partition.** The ECU configuration speaks of *partitions* (`EcucPartition`); the OS
container `OsApplication` points to the partition it implements with `OsAppEcucPartitionRef`
and to its core with `OsApplicationCoreRef` (10.2.9). The BSW distribution guide lists the
settings a BSW partition's OS-Application gets: trusted, with or without protection, and
`OsTrustedApplicationDelayTimingViolationCall` set (EXP 3.2.2). That flag lets a timing-protection
error raised while a caller is inside a trusted function wait until the call returns to an
OS-Application without the flag (SWS_OS 8.4.4, SWS_Os_00565).

```mermaid
stateDiagram-v2
    [*] --> ACCESSIBLE: StartOS, before any StartupHook
    ACCESSIBLE --> TERMINATED: terminate without restart
    ACCESSIBLE --> RESTARTING: terminate with restart
    RESTARTING --> ACCESSIBLE: AllowAccess()
```
*Only an accessible OS-Application can be used by others; a call into one that is restarting or terminated returns `E_OS_ACCESS`.*

**Termination and restart.** Terminating an OS-Application ends all its tasks and ISRs, disables
its interrupts, stops its alarms and schedule tables (SWS_Os_00447). With a restart requested it
enters `APPLICATION_RESTARTING`; an optional restart task (`OsRestartTask`) may be configured,
and the application becomes accessible again when it calls `AllowAccess()` itself
(SWS_Os_00500–00509, 10.2.9).

**Multicore makes them mandatory.** The AUTOSAR multicore OS is one OS with one configuration and
mostly one code base, but separate data per core; object IDs are unique across cores
(7.9.1, SWS_Os_00567). The *locatable entity* — the unit assigned to a core — is the
OS-Application: all its tasks and ISRs run on its core (SWS_Os_00570, 00571, 00573). Because
every task must run somewhere, OS-Applications are obligatory on multicore, also in SC1 and SC2
(7.9.3, SWS_Os_00764). Each core schedules on its own: a low-priority task on one core runs in
parallel with a high-priority task on another, and tasks never migrate (7.9.2) — what
multiprocessor scheduling theory calls *partitioned* fixed-priority scheduling (survey: Davis and
Burns, 2011).

| Across cores | Rule (SWS_OS) |
|---|---|
| Activate a task | allowed if access is granted; the call returns only after the remote activation (7.9.11, SWS_Os_00598); `ActivateTaskAsyn` reports errors only to the error hook (SWS_Os_00816) |
| Counter | incremented only by its own core (7.9.25, SWS_Os_00629) |
| Alarm, schedule table | driven only by a counter on the same core (SWS_Os_00630, 00631), but may activate tasks and set events on other cores (7.9.27, 7.9.28) |
| Resource | same core only; priority ceiling cannot work across cores, the generator rejects it (7.9.22, 7.9.30) |
| Spinlock | different cores only: a busy-wait lock; a task or ISR that takes a spinlock also assigned to a task or ISR on its own core gets an error (7.9.29, SWS_Os_00658, 00659) |
| Data | IOC (7.10) |

**IOC.** The Inter-OS-Application Communicator is part of the OS (SWS_Os_00671) and carries data
between OS-Applications on one core or across cores. It offers sender-receiver only — 1:1, N:1
and unqueued N:M — each transfer atomic, queued (`IocSend`/`IocReceive`, events) or unqueued
(`IocWrite`/`IocRead`, data) (7.10.3, 8.5.4.1). It may notify the receiver by a callback.
Its normal client is the RTE; inside one OS-Application the RTE alone is cheaper (7.10.2).

#### 2. In the Reference Package

| Item | Value in `NeoConf/NeoOs/Os/Os_EcucValues.arxml` |
|---|---|
| Cores | `OsNumberOfCores` 6 |
| OS-Applications | 12, two per core: one for QM, one for safety software; each has one `OsApplicationCoreRef` |
| Partitions | 12 `EcucPartition`, one per OS-Application, linked by `OsAppEcucPartitionRef` |
| Counters, alarm, tables | 4 counters; the one alarm uses `AlarmTimer`, the three schedule tables `SystemTimer` — each owned by the same OS-Application as its user |
| Spinlocks | no `OsSpinlock` container; the OS post-process script deletes the generated `GetSpinlock.c` |
| IOC | no `OsIoc` values; the RTE generator's `_neogen/neobuild/module/rtegen/iocNeeds.arxml` requests 31 IOC communications, all last-is-best (unqueued); 12 of them carry a measurement reference |

Trust, fencing and restart are attributes of the same containers (10.2.9). A project decides them from its
safety concept. The layout per core is in
[OS-Applications per core](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md);
how the cores start before `StartOS` is in
[Jump table and per-core entry](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/03_jump_table_and_per_core_entry.md).

#### 3. Worked Example
The three schedule tables of the reference package belong to the QM application of core 1, yet
the drive table `NeoTable_Drv` alone activates 23 different tasks on all six cores (58
activations over its 12 expiry points). Is that legal? Check the rules one by one:

1. Counter: the tables are driven by `SystemTimer`, owned by the same OS-Application, so the
   counter is incremented and processed on core 1 (SWS_Os_00629, 00630, 00643).
2. Activation: an expiry point may activate a task bound to another core (SWS_Os_00641), as long
   as the task grants access to the application that owns the table. Each task has a list for this,
   `OsTaskAccessingApplication` (10.2.31).
3. Cost: each remote activation needs a scheduling decision on the target core (7.9.11), so a
   tick that releases tasks on six cores does cross-core work on every one of them.

Moving one table to core 3 while keeping `SystemTimer` on core 1 would break rule 1, and the OS
generator must stop with an error (7.9.30, SWS_Os_00665).

#### 4. Elsewhere

| Concept | AUTOSAR OS | FreeRTOS (SMP) | Zephyr | Linux | ARINC 653 |
|---|---|---|---|---|---|
| Protection unit | OS-Application | task with MPU regions | memory domain of user threads | process | partition |
| Core binding | fixed per OS-Application | optional core affinity per task | optional CPU mask per thread | affinity, cpusets | (to verify) |
| Migration | never | allowed unless pinned | allowed unless pinned | allowed by default | (to verify) |
| Time partitioning | timing protection per task and ISR (7.7.2; classes SC2, SC4) | none | none | budgets via `SCHED_DEADLINE` | fixed time windows per partition |

An AUTOSAR OS-Application gives *space* isolation and a core binding. ARINC 653 avionics
partitions add fixed *time* windows as well. FreeRTOS (from V11) and Zephyr default to global
scheduling, so tasks may move between cores unless pinned (to verify for FreeRTOS versions).

**Related**
- [01 Timing extensions](01_timing_extensions.md) · [03 BSW distribution on multicore](03_bsw_distribution_on_multicore.md)
- Topics: [RTA-OS](../../../04_Operating-Systems/03_RTOS/11_RTAOS/README.md) ·
  [Multicore and variants](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/14_Multicore-and-Variants/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
