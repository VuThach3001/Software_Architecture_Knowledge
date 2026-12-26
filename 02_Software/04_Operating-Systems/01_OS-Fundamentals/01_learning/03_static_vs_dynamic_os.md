---
id: os-fundamentals-n-03-static-vs-dynamic-os
title: "Static versus dynamic operating systems"
kind: concept
packages: [NeoOs, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "1, 4.4, 4.5.3, 4.6.1, 4.6.3, 4.7, 7.9.2, 7.9.30, 7.11, 8.4" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsOS, OsTask, OsNumberOfCores] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/corepost/Os_Cfg.h", symbols: [NEO_NUM_TASKS, NEO_NUM_RESOURCES] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/corepost/Os_Cfg.c", symbols: [Os_const_tasks, Os_const_resources] }
status: reviewed
---

# Cornell Notes

## Topic: Static versus dynamic operating systems

### Cue Column
- What exactly is fixed at build time in a static OS, and what can still change at run time?
- Which AUTOSAR OS service creates a task? Which one allocates memory?
- What can a generator check offline that a dynamic OS only discovers in the field?
- What do the four scalability classes add to each other?
- Why does the priority ceiling need a static OS?
- Where does a dynamic OS still belong in a vehicle?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph ST["Static: decided before the build"]
        C["OS configuration: tasks, ISRs, resources, counters, priorities"] --> G["Generator with offline checks"]
        G --> T["Constant tables and sized stacks in C"]
        T --> B["Compiled and linked into the image"]
    end
    subgraph DY["Dynamic: decided while running"]
        S["Boot code"] --> K["Create task: allocate control block and stack from a heap"]
        K --> R["Run; create or delete more as needed"]
    end
    classDef os fill:#e0e0e0,stroke:#666
    classDef gen fill:#fff3b0,stroke:#a89120
    class C,T,B os
    class G gen
    class S,K,R os
```
*In a static OS every object exists before the first instruction runs; in a dynamic OS objects appear and disappear at run time, and so can the errors.*

**Two kinds of OS.** SWS_OS 1 starts by splitting operating systems into statically configured
and dynamically managed ones and puts AUTOSAR in the first group. It lists five traits: the OS is
configured and scaled statically, its real-time behaviour can be reasoned about, it schedules by
priority, it protects at run time (memory, timing), and it fits low-end controllers without
external resources. A dynamic OS — Linux, or FreeRTOS used with its heap — creates processes,
threads, queues and mutexes on demand while the system runs.

**What "static" fixes.** In OSEK and AUTOSAR the complete set of tasks, ISRs,
resources, events, counters, alarms, schedule tables and OS-Applications is in the configuration,
each with its priority, activation limit and owner. Consequences:

- **No creation service.** The OSEK API (ISO 17356-3) has no call to create or delete a task, and
  the AUTOSAR additions listed in SWS_OS 8.4 add none either. "Starting" a task means *activating*
  an object that already exists.
- **No dynamic memory.** The OS offers no services for dynamic memory management (SWS_OS 4.6.3).
  Control blocks, queues and stacks are sized by the generator.
- **No migration.** Tasks and ISRs are bound to a core; the scheduler never moves them
  (SWS_OS 4.5.3, 7.9.2).
- **Errors move to build time.** The generator must refuse, for example, a resource used from two
  cores, an alarm on a counter of another core, a cyclic spinlock order or an OS-Application on a
  core that does not exist (SWS_OS 7.9.30). In a dynamic OS the same mistakes show up as a failed
  call at run time, perhaps in the field.
- **Analysis becomes possible.** With all tasks, priorities and users of each resource known, a
  tool can compute resource ceilings ([note 02](02_priority_inversion_and_ceiling.md)), worst-case
  stack depth and response times ([RTOS basics](../../03_RTOS/01_RTOS-Basics/README.md)).

What stays dynamic is *behaviour*, not *structure*: which tasks get activated, by which alarm or
schedule table, in which application mode, and whether an OS-Application is terminated and
restarted after a protection error.

**Scaling statically.** Instead of loading features, the static OS is cut to size at build time.
OSEK does it with conformance classes ([note 01](01_tasks_scheduling_and_preemption.md));
AUTOSAR adds four scalability classes (SWS_OS 7.11, Table 4):

| Feature | SC1 | SC2 | SC3 | SC4 |
|---|---|---|---|---|
| OSEK OS (all conformance classes), counter and free-running-timer interfaces, schedule tables, stack monitoring | ✓ | ✓ | ✓ | ✓ |
| Protection hook | | ✓ | ✓ | ✓ |
| Timing protection, global time synchronisation | | ✓ | | ✓ |
| Memory protection, OS-Applications, service protection, trusted functions | | | ✓ | ✓ |

The hardware a class needs follows from it: timers with a high-priority interrupt for timing
protection, a global time source for synchronisation, an MPU for memory protection, privileged
and non-privileged CPU modes for trusted functions (SWS_OS 7.11, 4.6.1). Classes 3 and 4 always run with
extended error checking (SWS_Os_00327).

> [!NOTE]
> "Static" is not "simple". A static OS can still run hundreds of activations a second, switch
> application modes and restart a faulty OS-Application; only the *set* of objects is frozen.

#### 2. In the Reference Package

- The OS values in `NeoConf/NeoOs/Os/Os_EcucValues.arxml` hold the complete list of objects, one
  container per task, ISR or resource. One more container, `OsOS`, holds the global choices, such as
  the number of cores and the scalability class.
- The generated `_neogen/neobuild/filegroup/includes/corepost/Os_Cfg.h` freezes the counts as macros. In the **invented**
  training project of the ECU note [02 OS configuration values](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md)
  these are `NEO_NUM_TASKS` 21, `NEO_NUM_RESOURCES` 4 and `NEO_NUM_CORES` 3. The project configures five resources;
  the internal one does not appear in the count.
- The generated `_neogen/neobuild/filegroup/src_files/corepost/Os_Cfg.c` holds the task and resource
  tables as constant arrays (`Os_const_tasks`, `Os_const_resources`) whose sizes are the macros
  above: nothing is built at run time.
- Changing a task means editing the configuration and rebuilding: the OS tool compiles its own
  kernel into a library during the build.

The ECU notes go deep:
[02 OS configuration values](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md)
for the configuration,
[03 The generated kernel and its headers](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/03_generated_kernel_and_headers.md)
for the generation, and
[07 Processes and rasters](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)
for how a fixed set of tasks carries a much larger number of small functions.

#### 3. Worked Example
The same mistake in two worlds: a developer adds a fifth task that shares a lock with a task on
another core.

| Step | Static OS (AUTOSAR) | Dynamic RTOS (FreeRTOS with heap) |
|---|---|---|
| Write the code | Add `OsTask` and `OsTaskResourceRef` to the configuration | Call `xTaskCreate` and share a mutex handle |
| Build | Generator stops: resource used from two cores (SWS_OS 7.9.30) | Builds fine |
| First run | — | May work, or `xTaskCreate` fails for lack of heap at start-up |
| Field | — | Lock contention or a heap shortage appears under rare load |

The static OS turns two field risks — memory exhaustion and an unsafe cross-core lock — into one
build error. The cost is flexibility: a new task needs a new build.

#### 4. Elsewhere

| | AUTOSAR Classic OS | FreeRTOS | Zephyr | Linux | AUTOSAR Adaptive |
|---|---|---|---|---|---|
| Object creation | configuration only | `xTaskCreate` (heap) or `xTaskCreateStatic` (caller's memory) | `K_THREAD_DEFINE` at build time or `k_thread_create` at run time | `fork`, `clone`, `pthread_create` | processes started from manifests by Execution Management (to verify) |
| Dynamic memory | none in the OS | optional heap schemes | optional heap | virtual memory | yes |
| Typical use | control ECUs | small MCUs | MCUs and IoT | gateways, infotainment | high-performance ECUs on a POSIX OS (to verify) |

SWS_OS itself expects infotainment systems to keep proprietary OSes and offers an *OS
Abstraction Layer* with the AUTOSAR OS interface for running AUTOSAR components on them
(SWS_OS 1, 4.4); its immediate domain is body, chassis and powertrain, though nothing stops its use for
infotainment (SWS_OS 4.7). Many dynamic RTOS
projects get close to static behaviour by discipline: create everything at initialisation, never
delete, and allocate statically. MISRA C:2012 Rule 21.3, which bans the standard library's
allocation functions, pushes in the same direction (to verify the rule text).

**Related**
- [01 Tasks, scheduling and preemption](01_tasks_scheduling_and_preemption.md) · [02 Priority inversion and ceiling](02_priority_inversion_and_ceiling.md)
- [RTA-OS](../../03_RTOS/11_RTAOS/README.md) — configuration objects and the generated kernel · [FreeRTOS](../../03_RTOS/02_FreeRTOS/README.md) · [Zephyr](../../03_RTOS/03_Zephyr/README.md) · [Embedded Linux](../../02_Embedded-Linux/README.md)
- Specific side: [03 The generated kernel and its headers](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/03_generated_kernel_and_headers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
