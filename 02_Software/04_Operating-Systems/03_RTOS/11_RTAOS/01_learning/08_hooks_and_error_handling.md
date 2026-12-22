---
id: rtaos-n-08-hooks-and-error-handling
title: Hooks and error handling
kind: concept
packages: [NeoOs, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.1.2, 7.5, 7.7.3.2, 7.7.3.3, 7.9.4, 7.9.7, 7.12, 7.15, 8.7, 10.2.10, 10.2.16, 10.2.20" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c", symbols: [StartupHook, ErrorHook, StartupHook_NeoApp_0_Q_1] }
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_ErrorHook.c", symbols: [neo_OsShell_ErrorHook] }
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c_tpl" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/corepost/Os_Cfg.h", symbols: [StartupHook_NeoApp_0_Q_1] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/corepost/Os.h", symbols: [OSErrorGetServiceId, E_OS_LIMIT] }
status: reviewed
---

# Cornell Notes

## Topic: Hooks and error handling

### Cue Column
- Which hooks does OSEK define, and which does AUTOSAR add?
- In which order are system and application hooks called at start-up, shutdown and on an error?
- With whose rights does an application-specific hook run?
- How does an error hook find out which service failed, and with which parameters?
- Why does the OS not report its errors to Det or Dem?
- Where does a project switch hooks on, and in which files of the reference package do the hook functions live?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    SO["StartOS"] --> Y1["sync 1"]
    Y1 --> SH["StartupHook (system, every core)"]
    SH --> AH["StartupHook_App (own core, app rights)"]
    AH --> Y2["sync 2"]
    Y2 --> SCH["scheduling"]
    SCH -->|"service fails"| EH["ErrorHook, then ErrorHook_App"]
    SCH -->|"protection fault"| PH["ProtectionHook"]
    SCH -->|"ShutdownAllCores"| SDA["ShutdownHook_App (own core)"]
    SDA --> Y3["sync"]
    Y3 --> SD["ShutdownHook (system, every core)"]
    classDef os fill:#e0e0e0,stroke:#666
    classDef hook fill:#e6d9ff,stroke:#7d5fb2
    class SO,Y1,Y2,Y3,SCH os
    class SH,AH,EH,PH,SDA,SD hook
```
*System hooks wrap application hooks: first at start-up, last at shutdown; on an error the system hook comes first.*

**What a hook is.** A hook is a user function the OS calls at a defined moment. OSEK hooks run
at OS level, are global to the system and are written by the integrator (SWS_OS 7.12.1). The
family, with the switch that enables each one:

| Hook | From | Called | Switch |
|---|---|---|---|
| `StartupHook` | OSEK | Inside `StartOS`, before scheduling | `OsHooks/OsStartupHook` |
| `ShutdownHook(error)` | OSEK | Inside `ShutdownOS` | `OsShutdownHook` |
| `ErrorHook(error)` | OSEK | When a service returns an error other than `E_OK` | `OsErrorHook` |
| `PreTaskHook`, `PostTaskHook` | OSEK | Before a task starts running, after it stops (often for tracing) | `OsPreTaskHook`, `OsPostTaskHook` |
| `ProtectionHook(error)` | AUTOSAR, SC2–SC4 (SWS_Os_00542) | On protection errors; returns the reaction (note 06) | `OsProtectionHook` |
| `StartupHook_<App>`, `ShutdownHook_<App>`, `ErrorHook_<App>` | AUTOSAR, SC3/SC4 (00543) | Per OS-Application | `OsApplicationHooks` (10.2.10) |

**Order and rights.** The system startup hook runs before the application startup hooks
(SWS_Os_00236); the system shutdown hook runs after them (00237); on an error, the system error
hook runs first, then the error hook of the faulty application (00246). Application hooks run
with the rights of their OS-Application (00226, 00225, 00085), so a non-trusted application's
hook stays fenced. The order *between* applications is not defined (8.7.2). On multicore, the
global `StartupHook` runs on every core right after the first synchronisation, and each
application's hook only on its own core (00581, 00582); `ShutdownAllCores` runs the
application hooks, synchronises, then runs the global `ShutdownHook` on all cores (7.9.7.1,
00586–00588).

Hooks run in special contexts, so only a few services are allowed in them (the context table of
SWS_OS 7.7.3.2). Two more rules are easy to forget: `PostTaskHook` is not called when
`ShutdownOS` ends the running task (SWS_Os_00071), and if `ShutdownHook` returns, the OS
disables all interrupts and loops forever (SWS_Os_00425). A hook is therefore a place to record,
count and decide — not to do long work.

**Errors in the OS.** Every OS service that returns `StatusType` reports problems through that
value; the OSEK codes are `E_OS_ACCESS`, `E_OS_CALLEVEL`, `E_OS_ID`, `E_OS_LIMIT`,
`E_OS_NOFUNC`, `E_OS_RESOURCE`, `E_OS_STATE` and `E_OS_VALUE` (ISO 17356-3, public
knowledge). AUTOSAR adds codes for wrong service ids, illegal addresses, a missing
`TerminateTask`, services called with interrupts disabled, stack faults, the five protection
errors (memory, time, arrival, locked, exception), unavailable cores, spinlock misuse and
deadlocks, and null pointers (SWS_OS 7.15); their values are left to the implementation. A few rules turn
errors into calls:

- services without a `StatusType` result do not raise the error hook, except
  `ActivateTaskAsyn` and `SetEventAsyn` (SWS_Os_00367);
- a service called while interrupts are disabled is ignored with `E_OS_DISABLEDINT` (00093);
- a task that ends without `TerminateTask` is cleaned up and reported as `E_OS_MISSINGEND`
  (00052, 00069);
- a stack fault found by stack monitoring calls the ProtectionHook, or `ShutdownOS` without
  one, with `E_OS_STACKFAULT` (SWS_OS 7.5).

**Which service failed?** The OSEK error macros give the error hook context:
`OSErrorGetServiceId()` returns the service id, and `OSError_<Service>_<Param>()` returns its
arguments. SWS_Os_00439 requires them for every configured error hook, switched by two global
parameters (`OsUseGetServiceId`, `OsUseParameterAccess` in `OsOS`).

> [!NOTE]
> Unlike other BSW modules, the OS reports nothing to Det or Dem (SWS_OS 7.15). If a project
> wants that, its `ErrorHook` calls Det or Dem itself. Compare
> [development and production errors](../../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md).

#### 2. In the Reference Package
This part shows the structure and the files. The hook functions are not part of the kernel. They
belong to the OS shell, the project's layer around it:

| Step | Where |
|---|---|
| 1. The configuration switches hooks on: system hooks in `OsHooks`, application hooks in `OsApplicationHooks` | `NeoConf/NeoOs/Os/Os_EcucValues.arxml` |
| 2. The generator writes one prototype per configured application hook. The name ends with the name of the OS-Application, as in `StartupHook_<App>` | `_neogen/neobuild/filegroup/includes/corepost/Os_Cfg.h` |
| 3. The shell offers a template with the hook functions | `NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c_tpl` |
| 4. The project keeps its own copy of this file and adapts it, for example to the names of its OS-Applications | `NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c` |
| 5. `ErrorHook` in this file forwards the error code to `neo_OsShell_ErrorHook`, which is static code of the shell | `NeoOs/neo_OsShell/neo_OsShell_ErrorHook.c` |

So a configured hook needs a function with exactly the expected name. If it is missing, the linker
reports an undefined symbol.

The generated `Os.h` holds what an error hook works with:

- The status codes as numbers: `E_OK` is 0, the eight OSEK codes are 1–8 in the order listed above (so
  `E_OS_LIMIT` is 4), the codes of SWS_OS 7.15 are 9–23, and five vendor codes `E_OS_SYS_…` are 24–28.
- The macros `OSErrorGetServiceId` and `OSError_…` from part 1.

What an error hook does with a code is a decision of the project.

The startup hook is where the OS hands control back to the ECU state manager, see
[Starting the OS](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/08_starting_the_os.md);
the shutdown path is in
[Init, shutdown and special tasks](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/13_init_shutdown_and_special_tasks.md)
and [Shutdown and after-run](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md).

#### 3. Worked Example
An invented example: a 10 ms task allows one activation (`OsTaskActivation = 1`). It overruns, and
the schedule table activates it again while it is still running.

```mermaid
sequenceDiagram
    participant ST as Schedule table
    participant K as Kernel
    participant EH as ErrorHook
    participant EA as ErrorHook_App
    ST->>K: ActivateTask(T_10ms)
    K->>K: already 1 activation: limit reached
    K->>EH: ErrorHook(E_OS_LIMIT)
    EH->>K: OSErrorGetServiceId() = ActivateTask
    EH->>K: OSError_ActivateTask_TaskID() = T_10ms
    K->>EA: ErrorHook of the faulty application, if configured
    Note over K: the activation is lost, T_10ms continues its current run
```
*The error hook learns both the service and the task, so a per-task overrun counter is possible.*

A project can use this during development to find the task that overruns most often.

#### 4. Elsewhere
| System | Hooks | Error path |
|---|---|---|
| AUTOSAR / OSEK OS | Startup, shutdown, error, pre/post task, protection; per application | `StatusType` plus error hook with service id and parameters |
| FreeRTOS | `vApplicationIdleHook`, `vApplicationTickHook`, `vApplicationStackOverflowHook`, `vApplicationMallocFailedHook` | Return codes, `configASSERT` |
| Zephyr | `k_sys_fatal_error_handler`, thread-analyser and tracing hooks | Negative errno values, assertions |
| Linux kernel | Tracepoints, notifier chains | errno, oops and panic |

**Related**
- [06 OS-Applications and protection](06_os_applications_and_protection.md) · [07 Multicore and IOC](07_multicore_and_ioc.md) · [01 OSEK and the AUTOSAR OS standard](01_osek_and_autosar_os_standard.md)
- AUTOSAR side: [Mode management](../../../../19_AUTOSAR/07_Mode-Management/README.md)
- Specific side: [NeoOs package page](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
