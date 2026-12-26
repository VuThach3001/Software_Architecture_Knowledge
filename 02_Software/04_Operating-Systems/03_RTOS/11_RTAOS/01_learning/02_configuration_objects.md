---
id: rtaos-n-02-configuration-objects
title: Configuration objects of the AUTOSAR OS
kind: concept
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.6.1, 7.9.1, 7.9.15, 7.9.30, 7.9.31, 10.2 (10.2.1, 10.2.3, 10.2.9, 10.2.12, 10.2.13, 10.2.14, 10.2.17, 10.2.20, 10.2.22, 10.2.23, 10.2.30, 10.2.31), 10.3" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsOS, OsTask, OsIsr, OsResource, OsCounter, OsAlarm, OsScheduleTable, OsApplication, OsAppMode] }
    - { package: NeoOs, path: "NeoOs/Os/Os_EcucParamDef_confrules.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Configuration objects of the AUTOSAR OS

### Cue Column
- Which object kinds can an AUTOSAR OS configuration contain, and which of them run code?
- How do the objects reference each other (who points at whom)?
- Which configuration class do priority, preemptability and ISR category have, and why does that matter?
- What does `OsTaskPriority = 0` mean, and why is the value only relative?
- Which application mode must always exist, and why?
- How do you count the objects of a project, and which kinds may stay empty?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    OSOS["OsOS: status, class, cores, hooks"]
    APP["OsApplication"]
    T["OsTask"]
    I["OsIsr"]
    R["OsResource"]
    E["OsEvent"]
    C["OsCounter"]
    A["OsAlarm"]
    ST["OsScheduleTable"]
    M["OsAppMode"]
    SL["OsSpinlock"]
    APP -->|"owns"| T
    APP -->|"owns"| I
    APP -->|"owns"| C
    APP -->|"owns"| A
    APP -->|"owns"| ST
    T -->|"uses"| R
    T -->|"waits for"| E
    I -->|"uses"| R
    A -->|"driven by"| C
    ST -->|"driven by"| C
    A -->|"activates"| T
    ST -->|"activates"| T
    T -->|"autostart in"| M
    T -->|"locks"| SL
    classDef os fill:#e0e0e0,stroke:#666
    classDef run fill:#cfe8ff,stroke:#4a78a8
    class OSOS,APP,R,E,C,A,ST,M,SL os
    class T,I run
```
*Only tasks and ISRs run code (blue); every other object is a tool that controls when they run or what they may touch.*

**Everything is declared up front.** The AUTOSAR OS has no "create task" call. Every object
it will ever manage is listed in the ECU configuration, as containers of the parameter
definition in SWS_OS chapter 10.2, and the generator turns them into constant tables. One
configuration covers all cores, and every id (task id, resource id, …) is unique across the
whole ECU (SWS_Os_00567). In OSEK the same list was written in OIL (ISO 17356-6); AUTOSAR
keeps the object model but stores it as ARXML values — the OS parameter definition even
names OIL as the source of several attributes.

**The object kinds** (SWS_OS 10.2, with the section of each container):

| Container | What it is | Key parameters |
|---|---|---|
| `OsOS` (10.2.20) | Global settings | `OsStatus` (STANDARD/EXTENDED), `OsScalabilityClass`, `OsNumberOfCores`, hooks in `OsHooks` |
| `OsTask` (10.2.31) | A schedulable piece of code | `OsTaskPriority`, `OsTaskSchedule` (FULL/NON), `OsTaskActivation`, resource and event refs, `OsTaskAutostart` |
| `OsIsr` (10.2.17) | An interrupt handler | `OsIsrCategory` (CATEGORY_1/CATEGORY_2), resource refs, timing protection |
| `OsResource` (10.2.22) | A lock with a ceiling priority | `OsResourceProperty`: STANDARD, LINKED or INTERNAL |
| `OsEvent` (10.2.14) | A bit a task can wait for | `OsEventMask` |
| `OsCounter` (10.2.13) | A tick source | `OsCounterType` (HARDWARE/SOFTWARE), `OsCounterMaxAllowedValue`, `OsCounterMinCycle`, `OsCounterTicksPerBase`, `OsSecondsPerTick` |
| `OsAlarm` (10.2.3) | One timed action on a counter | action: activate task, set event, callback, increment counter; autostart |
| `OsScheduleTable` (10.2.23) | A table of timed actions | duration, repeating, expiry points with offsets, synchronisation |
| `OsApplication` (10.2.9) | Owner of objects; protection and core unit | `OsTrusted`, `OsApplicationCoreRef`, refs to owned objects, hooks |
| `OsAppMode` (10.2.12) | A start-up mode selecting autostart objects | at least `OSDEFAULTAPPMODE` (10.2.1) |
| `OsSpinlock` (10.2.30), `OsIoc` (10.3) | Multicore lock; inter-application channels | successor order, lock method; channel data |

Two rules make the table readable. **Priorities are relative**: `OsTaskPriority` only orders
tasks, with 0 as the lowest and larger numbers higher, as in ISO 17356-3 (10.2.31). **Ownership
lives in the OS-Application**: a task does not name its owner; the OS-Application lists its
tasks, ISRs, counters, alarms and schedule tables, and every such object must belong to one
when OS-Applications are used (SWS_OS 7.6.1). Resources and spinlocks belong to nobody; access
to them is granted instead.

**Static means pre-compile.** The parameters that shape the kernel — `OsTaskSchedule`,
`OsIsrCategory`, `OsStatus` and `OsUseResScheduler`, for example — are allowed only at
pre-compile time in every variant (chapter 10 tables). The generator may therefore size arrays,
choose code paths and drop unused services at build time. The module as a whole supports only
`VARIANT-PRE-COMPILE` and declares no post-build variant support (10.2.1); a handful of
parameters carry a post-build mark in their tables, but the object set itself never changes
after the build.

**Application modes.** `StartOS(mode)` selects which tasks, alarms and schedule tables
autostart (SWS_OS 7.9.15, 7.9.31). An `OsAppMode` named `OSDEFAULTAPPMODE` must always exist
for ISO 17356 compatibility (10.2.1). These modes are *OS* modes; they have nothing to do with
the modes of BswM or the ECU state manager.

> [!TIP]
> Read a configuration in this order: `OsOS` (what class and how many cores), the
> OS-Applications (who owns what, on which core), then tasks and ISRs, then the time objects
> that activate them.

#### 2. In the Reference Package
`NeoConf/NeoOs/Os/Os_EcucValues.arxml` holds the project values. One container is one
object, so counting containers gives the size of the system. The counts below belong to an **invented** training
project, the same as in the ECU notes:

| Kind | Count (invented) | Kind | Count (invented) |
|---|---|---|---|
| `OsTask` | 21 | `OsCounter` | 3 |
| `OsIsr` | 15 | `OsAlarm` | 2 |
| `OsResource` | 5 | `OsScheduleTable` | 2 |
| `OsApplication` | 4 | `OsAppMode` | 2 |

Not every kind must be used. A system of basic tasks needs no `OsEvent`. Channels of the IOC come from the
RTE generator, so a project file need not hold an `OsIoc` container.

Besides the standard containers the file has vendor containers of RTA-OS, such as
`OsRTATarget` (the port and its version) and `OsTrace`, defined in the vendor parameter
definition `NeoOs/Os/Os_EcucParamDef_confrules.arxml`. The OS tool does not read these
values directly: the scheduling extension exports an extended copy with more counters and
alarms for the RTE. Every container and number is explained in
[OS configuration values](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md);
the naming scheme of the tasks is in
[Task naming](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/04_task_naming_core_partition_raster.md).

#### 3. Worked Example
A self-written OIL fragment and the AUTOSAR containers it maps to:

```text
TASK Speed_10ms {            -> OsTask Speed_10ms
  PRIORITY = 5;              ->   OsTaskPriority = 5
  SCHEDULE = FULL;           ->   OsTaskSchedule = FULL
  ACTIVATION = 1;            ->   OsTaskActivation = 1
  AUTOSTART = FALSE;         ->   (no OsTaskAutostart container)
  RESOURCE = SpeedBuf;       ->   OsTaskResourceRef -> OsResource SpeedBuf
};
ALARM Alm_10ms {             -> OsAlarm Alm_10ms
  COUNTER = SysTick;         ->   OsAlarmCounterRef -> OsCounter SysTick
  ACTION = ACTIVATETASK { TASK = Speed_10ms; };
};                           ->   OsAlarmAction/OsAlarmActivateTask
```

What OIL does not have: the owner. In ARXML the task also needs an `OsApplication` whose
`OsAppTaskRef` points at it, and that application needs an `OsApplicationCoreRef`.

#### 4. Elsewhere
| System | Where the object set is declared | Created at run time? |
|---|---|---|
| OSEK OS (Trampoline) | OIL file; Trampoline also reads ARXML | No |
| AUTOSAR Classic OS | ARXML values of SWS_OS 10.2 | No |
| FreeRTOS | `FreeRTOSConfig.h` for features; tasks, queues, timers in code | Yes (`xTaskCreate`), or with static buffers |
| Zephyr | Kconfig for features; `K_THREAD_DEFINE` and similar macros, or calls | Both |

The AUTOSAR choice costs flexibility but lets the generator check the whole system — for
example that no resource is shared across cores (SWS_OS 7.9.30) — before any code runs.

**Related**
- [01 OSEK and the AUTOSAR OS standard](01_osek_and_autosar_os_standard.md) · [03 Generator and generated kernel](03_generator_and_generated_kernel.md) · [05 Counters, alarms and schedule tables](05_counters_alarms_schedule_tables.md)
- Configuration in general: [Parameter definition and values](../../../../19_AUTOSAR/06_ECU-Configuration/01_learning/01_parameter_definition_and_values.md) · [Vendor-specific module definitions](../../../../19_AUTOSAR/06_ECU-Configuration/01_learning/03_vendor_specific_module_definitions.md)
- Specific side: [OS configuration values](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
