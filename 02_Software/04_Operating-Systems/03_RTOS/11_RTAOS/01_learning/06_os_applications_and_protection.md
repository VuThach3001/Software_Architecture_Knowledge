---
id: rtaos-n-06-os-applications-and-protection
title: OS-Applications and protection
kind: concept
packages: [NeoOs, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.6, 7.7, 7.7.1, 7.7.2, 7.7.3, 7.7.5, 7.8, 7.11, 8.7.1, 10.2.9, 10.2.16, 10.2.20" }
    - { release: R19-11, document: SRS_OS, section: "4.2.2" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsApplication, OsApplicationCoreRef, OsAppEcucPartitionRef, OsAppTaskRef, OsAppIsrRef] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c", symbols: [StartupHook_NeoApp_0_Q_1] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/corepost/Os_Cfg.h", symbols: [OS_NUM_APPLICATIONS] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/corepost/Os_Cfg.c", symbols: [Os_const_applications] }
status: reviewed
---

# Cornell Notes

## Topic: OS-Applications and protection

### Cue Column
- What is an OS-Application, and which objects must belong to one?
- What separates a trusted from a non-trusted OS-Application, and what does "trusted with protection" add?
- Which three kinds of protection does the OS offer, and in which scalability classes?
- Why does AUTOSAR use execution budgets instead of deadline monitoring?
- What can the ProtectionHook decide, and what happens if there is none?
- How does a non-trusted application call privileged code?
- In which configuration containers does a project describe its OS-Applications and their protection?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph NT["Non-trusted OS-Application (user mode)"]
        T1["tasks, ISRs"]
        D1["private data and stacks"]
    end
    subgraph TR["Trusted OS-Application (privileged)"]
        T2["tasks, ISRs"]
        TF["trusted functions"]
    end
    OS["OS kernel: MPU set-up, budgets, service checks"]
    PH["ProtectionHook"]
    T1 -->|"CallTrustedFunction"| TF
    T1 -.->|"illegal write"| OS
    OS -->|"E_OS_PROTECTION_MEMORY"| PH
    PH -->|"ignore, kill task, kill application, restart, shut down"| OS
    classDef app fill:#cfe8ff,stroke:#4a78a8
    classDef os fill:#e0e0e0,stroke:#666
    class T1,D1,T2,TF app
    class OS,PH os
```
*The OS fences each OS-Application; crossing the fence is allowed only through trusted functions, and every violation ends in one ProtectionHook decision.*

**The unit of isolation.** OSEK had no notion of several applications on one processor, so a
fault in one supplier's code could show up in another's (SRS_Os_11001). AUTOSAR groups tasks,
ISRs, alarms, schedule tables and counters into **OS-Applications** (SWS_OS 7.6). When they are
used, every such object belongs to exactly one; objects of the same OS-Application may use each
other, and access to foreign objects must be granted in the configuration (SWS_Os_00448).
Resources (and spinlocks) belong to nobody but are granted the same way.

**Trusted or not** (SWS_OS 7.6.1):

| | Trusted | Non-trusted |
|---|---|---|
| Processor mode | Privileged, where supported | Non-privileged |
| Memory | Unrestricted, unless `OsTrustedApplicationWithProtection` is set (SWS_Os_00795) | Only its own sections and assigned peripherals |
| Timing protection | Optional (SWS_Os_00089) | Always (SWS_Os_00028) |
| API | Full, including `ShutdownOS` and terminating others | Restricted; `ShutdownOS` ignored (SWS_Os_00054) |

The OS assumes trusted code never causes a memory fault; if it does, shutting down may be the
only option. "Trusted with protection" keeps the privileged mode but fences writes like a
non-trusted application.

**Application states.** Every OS-Application is *accessible* after `StartOS`, before any
startup hook (SWS_Os_00500). Termination makes it *terminated*, or *restarting* if a restart was
requested; a restarting application becomes accessible again when it calls `AllowAccess`
(00502, 00503). Services on objects of an application that is not accessible return
`E_OS_ACCESS` (00509). Terminating an application kills its tasks and ISRs, disables its
interrupts and stops its alarms and schedule tables (00447).

**Three kinds of protection** (SWS_OS 7.7), available as the scalability class allows (note 01):

- **Memory protection** (7.7.1, SC3/SC4, needs an MPU). Based on sections: OS-Application
  data, task and ISR private data and stacks, code. Non-trusted code may not write the OS's data
  or stack (00198), nor another application's data or stacks (00207, 00355); shared library code
  stays executable by everyone (00081). A violation calls the ProtectionHook with
  `E_OS_PROTECTION_MEMORY` (00044).
- **Timing protection** (7.7.2, SC2/SC4). A missed deadline does not show *who* is guilty: the
  task that misses is often the victim of another that ran too long. So the OS enforces causes
  instead: an **execution budget** per task and ISR (`E_OS_PROTECTION_TIME`), a minimum
  **inter-arrival time frame** (`E_OS_PROTECTION_ARRIVAL`) and **lock budgets** for resources
  and disabled interrupts (`E_OS_PROTECTION_LOCKED`).
- **Service protection** (7.7.3, SC3/SC4). Extended-status checks plus five cases: invalid
  handles or out-parameters (`E_OS_ILLEGAL_ADDRESS`), wrong calling context, missing calls (a task
  ending while holding a resource), services with global effect, and objects of other
  applications without permission.

Category 1 ISRs are invisible to the OS, so they cannot be protected; with OS-Applications they
must belong to a trusted one (SWS_OS 7.7).

**Trusted functions** (7.7.5). A trusted OS-Application may export services; any application
calls them with `CallTrustedFunction(index, params)`, typically through a trap that switches to
privileged mode. `CheckTaskMemoryAccess` and `CheckISRMemoryAccess` let the callee check that a
pointer it received really belongs to the caller.

**Protection error handling** (7.8). The OS detects the error at the point it happens and calls
the user's `ProtectionHook(error)`, which runs with OS rights (00211) and returns one action:

| Return value | Reaction |
|---|---|
| `PRO_IGNORE` | Continue; allowed only for `E_OS_PROTECTION_ARRIVAL` (00106); for any other error it leads to `ShutdownOS` (00475) |
| `PRO_TERMINATETASKISR` | Kill the faulty task or ISR; release its resources, re-enable interrupts (00553, 00108) |
| `PRO_TERMINATEAPPL` | Kill the whole OS-Application (00554) |
| `PRO_TERMINATEAPPL_RESTART` | Kill it and activate its `OsRestartTask` (00555, 00111) |
| `PRO_SHUTDOWN` | `ShutdownOS` (00556) |

For `E_OS_PROTECTION_ARRIVAL` only `PRO_IGNORE` and `PRO_SHUTDOWN` are valid; any other value
also shuts down (SWS_Os_00506). Without a ProtectionHook, every protection error shuts the OS
down (SWS_Os_00107); an invalid return value counts as "no hook" (00308). The hook exists in
SC2, SC3 and SC4 (00542).

#### 2. In the Reference Package
This part shows the structure and the files.

```mermaid
flowchart LR
    C["Os_EcucValues.arxml<br/>one OsApplication container each"] --> G["OS generator"]
    G --> T["Os_Cfg.c<br/>constant table of applications"]
    G --> H["Os_Cfg.h<br/>counts and prototypes"]
    S["OS shell<br/>hook functions"] -->|"includes"| H
    T -->|"read by"| K["kernel"]
    K -->|"calls"| S
    classDef cfg fill:#fff3b0,stroke:#a89120
    classDef os fill:#e0e0e0,stroke:#666
    class C cfg
    class G,T,H,K,S os
```
*An OS-Application exists only in the configuration. The generator turns it into a constant table that the kernel reads.*

The package has 12 OS-Applications, two per core: one for QM software and one for safety software.
Their names follow `NeoApp_<core>_<partition>_1`. A container is mostly a list of references. All 12
together hold:

| Reference | Count | Meaning |
|---|---|---|
| `OsAppTaskRef` | 97 | every task has one owner |
| `OsAppIsrRef` | 80 | every ISR has one owner |
| `OsAppCounterRef`, `OsAppAlarmRef`, `OsAppScheduleTableRef` | 4, 1, 3 | the time objects |
| `OsApplicationCoreRef` | 12 | the core of each application |
| `OsAppEcucPartitionRef` | 12 | the partition that each application implements |

The first three rows show the rule of SWS_OS 7.6 in practice: the counts equal the numbers of
configured objects, and no object appears twice.

The protection settings are spread over three containers of the same file. All have standard names:

| Question | Where a project answers it |
|---|---|
| Which kinds of protection exist at all? | scalability class in `OsOS` (10.2.20) |
| Is an application trusted, and is a trusted one fenced? | attributes of its `OsApplication` container (10.2.9) |
| Who decides after a protection error? | `OsHooks` (10.2.16) |
| Can an application be restarted? | `OsRestartTask` in the `OsApplication` container (10.2.9) |

This note makes no statement about the protection settings of a particular build. Which application
owns what on which core is in
[OS-Applications per core](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md).

#### 3. Worked Example
An invented ECU, not the reference package: a QM task in a non-trusted application writes through a
stale pointer into the data of an ASIL application on the same core.

1. The MPU blocks the write and raises an exception; the OS maps it to
   `E_OS_PROTECTION_MEMORY` (SWS_Os_00044).
2. `ProtectionHook(E_OS_PROTECTION_MEMORY)` runs. `PRO_IGNORE` is not allowed (it is not an
   arrival error), so the choice is between the task, the application, or the ECU.
3. A safety concept that tolerates losing QM functions returns `PRO_TERMINATEAPPL_RESTART`: the
   QM application's tasks die, its interrupts are disabled, and its restart task re-initialises
   it, while the ASIL application keeps running.
4. Without a configured `OsRestartTask` the same return value shuts the OS down (SWS_Os_00557).

#### 4. Elsewhere
| System | Isolation unit | Mechanism | Timing enforcement |
|---|---|---|---|
| AUTOSAR Classic OS | OS-Application | MPU, privileged mode, trusted functions | Budgets (SC2/SC4) |
| FreeRTOS-MPU | Restricted task | MPU regions per task, system calls through wrappers | None built in |
| Zephyr | User-mode thread, memory domain | MPU or MMU, system calls | None built in (to verify) |
| Linux, AUTOSAR Adaptive | Process | MMU, separate address spaces | Scheduler policies, cgroups |

**Related**
- [01 OSEK and the AUTOSAR OS standard](01_osek_and_autosar_os_standard.md) · [07 Multicore and IOC](07_multicore_and_ioc.md) · [08 Hooks and error handling](08_hooks_and_error_handling.md)
- AUTOSAR side: [Timing and multicore](../../../../19_AUTOSAR/18_Timing-and-Multicore/README.md)
- Specific side: [OS-Applications per core](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
