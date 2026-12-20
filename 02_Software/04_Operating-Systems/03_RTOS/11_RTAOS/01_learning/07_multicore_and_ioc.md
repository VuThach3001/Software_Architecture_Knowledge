---
id: rtaos-n-07-multicore-and-ioc
title: Multicore and the IOC
kind: flow
packages: [NeoOs, NeoConf, NeoESM, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "4.5, 7.9.1, 7.9.2, 7.9.3, 7.9.4, 7.9.5, 7.9.7, 7.9.10, 7.9.11, 7.9.15, 7.9.22, 7.9.25, 7.9.29, 7.10, 8.5.4" }
  code:
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_Prv.c", symbols: [EcuM_Prv_StartSlaveCores, StartCore, StartOS] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/corepost/Os.h", symbols: [Os_StartCoreGate, Os_AwaitStartup] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/corepost/Ioc.h", symbols: [IocWrite_, IocRead_] }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsNumberOfCores, OsApplicationCoreRef] }
status: draft
---

# Cornell Notes

## Topic: Multicore and the IOC

### Cue Column
- What is the master core, and how are the other cores started?
- At which two points does `StartOS` synchronise the cores, and what happens between them?
- Why are OS-Applications obligatory on multicore, even in SC1?
- Which OS services work across cores, and which stay local?
- Why do resources not protect data between cores, and what replaces them?
- What does the IOC transfer, in which patterns, and who calls it?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant M as Master core 0
    participant S1 as Core 1
    participant S2 as Core 2
    M->>S1: StartCore(1)
    M->>S2: StartCore(2)
    M->>M: StartOS(mode)
    S1->>S1: StartOS(DONOTCARE)
    S2->>S2: StartOS(DONOTCARE)
    Note over M,S2: sync point 1: same app mode checked
    Note over M,S2: global StartupHook on every core, then app hooks on their own core
    Note over M,S2: sync point 2, then autostart objects and scheduling per core
```
*All cores meet twice inside `StartOS`; before the first meeting each core must have been started by software (SWS_OS 7.9.4).*

**One OS, many cores.** The AUTOSAR multicore OS is not a set of virtual ECUs: all cores share
one configuration and mostly one code base, but each core has its own kernel data (SWS_OS
7.9.1). Each core schedules on its own by priority; a low-priority task on one core may run in
parallel with a high-priority task on another (7.9.2). Tasks never migrate.

**OS-Applications are the unit placed on a core.** `OsApplicationCoreRef` binds an
OS-Application to a core, and all its tasks and ISRs run there (SWS_Os_00570, 00571). Because
every task must run somewhere, OS-Applications become obligatory on multicore, in every
scalability class; SC1 may then still run with standard status (7.9.3, SWS_Os_00764, 00763).

**Start-up** (7.9.4, 7.9.5, 7.9.15). AUTOSAR assumes master-slave booting: hardware starts one
core, and software activates the others with `StartCore`; parallel-booting chips must emulate
this (SWS_Os_00577). `OsNumberOfCores` caps the cores the OS controls. Every started core then
calls `StartOS`; only one needs a real application mode, the others may pass `DONOTCARE`, and
differing modes stop the system in an endless loop (00608–00610). `StartOS` synchronises twice:
before the global `StartupHook`, and after the OS-Application hooks, before scheduling (00579,
00580). `StartCore` after `StartOS` returns `E_OS_ACCESS` (00606). Cores outside AUTOSAR are
started with `StartNonAutosarCore` (00584).

**What works across cores** (7.9.8 ff.):

| Service | Across cores? |
|---|---|
| `ActivateTask`, `SetEvent` | Yes, if access is granted; the call waits until the other core has acted (SWS_Os_00596, 00598). `ActivateTaskAsyn` and `SetEventAsyn` do not wait and report errors only to the error hook (00816, 00817) |
| Interrupt disable/enable | Local core only (00590–00595) |
| Counters, alarms, schedule tables | A counter is advanced only by its own core; alarms and tables use a counter of their own core (00629–00631) |
| `GetResource` | Same core only: ceiling priorities are local (7.9.22); the generator rejects cross-core resources (7.9.30) |
| Shutdown | `ShutdownAllCores` shuts every core down in step; `ShutdownOS` only the caller's core (7.9.7, 7.9.18) |

**Spinlocks** (7.9.29) replace resources between cores. `GetSpinlock` busy-waits on a lock
variable built on an atomic test-and-set; `TryToGetSpinlock` returns at once. Two deadlocks are
possible. *Interference*: a task on the same core preempts the holder and spins forever — the
OS rejects a spinlock already held on the same core (SWS_Os_00658), and `OsSpinlockLockMethod`
can lock interrupts or take `RES_SCHEDULER` while holding it. *Nesting*: two cores take two
locks in opposite order — prevented by a configured successor order (00660, 00661), with release
in LIFO order (00801).

**The IOC** (7.10) carries data between OS-Applications, in particular across cores or memory
protection borders; it is part of the OS (SWS_Os_00671).

```mermaid
flowchart LR
    subgraph A0["OS-Application on core 0"]
        S["SWC: Rte_Write"]
    end
    subgraph RTE["RTE"]
        RW["generated write"]
        RR["generated read"]
    end
    subgraph OS["OS: IOC"]
        W["IocWrite_ch"]
        BUF["buffer in shared section"]
        R["IocRead_ch"]
    end
    subgraph A1["OS-Application on core 1"]
        D["SWC: Rte_Read"]
    end
    S --> RW --> W --> BUF --> R --> RR --> D
    classDef app fill:#cfe8ff,stroke:#4a78a8
    classDef rte fill:#ffe4b3,stroke:#b07a1f
    classDef os fill:#e0e0e0,stroke:#666
    class S,D app
    class RW,RR rte
    class W,BUF,R os
```
*Components never call the IOC: the RTE does, through one generated function pair per channel.*

- **Only sender-receiver**: 1:1, N:1 and N:M (unqueued only). Client-server is translated by the
  RTE (7.10.3.1).
- **Unqueued** (last-is-best, `IocWrite`/`IocRead`) or **queued** (FIFO with a configured length,
  `IocSend`/`IocReceive`). Each operation is atomic; with N:1 every sender has its own function.
- **Generated per channel**, not reentrant: the same channel function must not be called
  concurrently (7.10.4).
- **Optional notification** of the receiver by a callback, often from a category 2 ISR (7.10.3.2).
- **Buffers are memory-mapped** per sending OS-Application with `OS_<IE>_START_SEC_…` sections
  (SWS_Os_00824).

#### 2. In the Reference Package
| Fact | Where |
|---|---|
| `OsNumberOfCores` = 6; 12 OS-Applications, two per core | `NeoConf/NeoOs/Os/Os_EcucValues.arxml` |
| The ECU state manager starts the cores in a loop over the configured OS cores, calling `StartCore` and its own error hook on failure, before `StartOS` | `EcuM_Prv_StartSlaveCores` in `NeoESM/EcuM/EcuM_Prv.c` |
| `Os_StartCoreGate` is a macro for the vendor service `Os_AwaitStartup`: core 0 passes at once, the other cores wait until core 0's `StartCore` releases them — a gate, not a barrier where all cores meet | `Os.h` in `includes/corepost` |
| No `OsSpinlock` (0 spinlocks); the post-process deletes the generated `GetSpinlock.c` among eight services, and code uses the platform's own lock services | OS values; generated kernel |
| `Ioc.h` declares 30 `IocWrite_…` and 21 `IocRead_…` functions and no `IocSend_`/`IocReceive_`: only unqueued channels (`IocWrite` is the unqueued form, 8.5.4.1). Writers outnumber readers because one task reads nine channels together through a single generated group-read function of the vendor, not through `IocRead_…`; several short write and read functions are plain macros on a shared variable | `_neogen/neobuild/filegroup/includes/corepost/Ioc.h` |

Where each OS-Application runs and why is in
[OS-Applications per core](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md);
the start-up across cores is in
[Starting the OS](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/08_starting_the_os.md);
how init steps hop between cores with `ChainTask` instead of spinlocks is in
[Init, shutdown and special tasks](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/13_init_shutdown_and_special_tasks.md).

#### 3. Worked Example
*A nesting deadlock and its fix.* Task A on core 0 needs locks `L1` then `L2`; task B on core 1
needs `L2` then `L1`.

1. A takes `L1`; at the same moment B takes `L2`.
2. A spins on `L2`, B spins on `L1`: both cores are stuck for good.
3. Fix: configure the successor order `L1 → L2` (`OsSpinlockSuccessor`). B's request for `L1`
   while holding `L2` now fails with `E_OS_NESTING_DEADLOCK` (SWS_Os_00661) instead of hanging, which points the
   integrator at the wrong order. B is rewritten to take `L1` first.

#### 4. Elsewhere
| System | Multicore model | Cross-core lock | Data exchange |
|---|---|---|---|
| AUTOSAR Classic OS | Static partitioning: OS-Applications bound to cores | Spinlocks with configured order | IOC, called by the RTE |
| FreeRTOS SMP (V11, to verify) | One kernel, tasks may run on any core unless pinned | Kernel locks; task-level mutexes | Queues |
| Zephyr SMP | One kernel, threads migrate unless CPU-masked | `k_spinlock` | Kernel objects, message queues |
| Linux | SMP with load balancing | Spinlocks, mutexes, futexes | Shared memory, pipes, sockets |

The AUTOSAR choice — no migration, fixed cores, explicit channels — gives up load balancing
but keeps each core's schedule analysable on its own.

**Related**
- [03 Generator and generated kernel](03_generator_and_generated_kernel.md) · [04 Tasks, ISRs and resources](04_tasks_isrs_resources.md) · [06 OS-Applications and protection](06_os_applications_and_protection.md)
- AUTOSAR side: [Timing and multicore](../../../../19_AUTOSAR/18_Timing-and-Multicore/README.md) · [Mode management](../../../../19_AUTOSAR/07_Mode-Management/README.md)
- Specific side: [OS-Applications per core](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
