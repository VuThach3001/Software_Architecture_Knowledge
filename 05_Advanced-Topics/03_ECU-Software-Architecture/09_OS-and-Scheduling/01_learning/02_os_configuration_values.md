---
id: ecu-os-and-scheduling-n-02-os-configuration-values
title: "OS configuration values: what Os_EcucValues declares"
kind: concept
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.1, 7.3, 7.4, 7.6, 7.11, 7.12, 10.2" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsOS, OsTask, OsIsr, OsApplication, OsScheduleTable] }
    - { package: NeoOs, path: "NeoOs/Os/Os_EcucParamDef_confrules.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: OS configuration values: what Os_EcucValues declares

### Cue Column
- Which containers of the AUTOSAR OS parameter definition does the project fill, and how many of each?
- Which protection features does each scalability class of the AUTOSAR OS bring?
- How many ISRs are category 1 and how many category 2?
- Which hooks does the OS know, globally and per OS-Application?
- What does the time base of the counters (ticks per second) mean for schedule-table offsets?
- Which values are *not* in this file but only in the exported configuration?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    OS["Os module values"] --> OSOS["OsOS: cores, class, hooks"]
    OS --> APP["OsApplication x12"]
    OS --> TASK["OsTask x97"]
    OS --> ISR["OsIsr x80"]
    OS --> RES["OsResource x14"]
    OS --> CNT["OsCounter x4"]
    OS --> ALM["OsAlarm x1"]
    OS --> ST["OsScheduleTable x3"]
    OS --> MODE["OsAppMode x3"]
    ST --> EP["expiry points x18"]
    EP --> ACT["task activations x65"]
    APP -.->|"owns"| TASK
    APP -.->|"owns"| ISR
    classDef os fill:#e0e0e0,stroke:#333
    class OS,OSOS,APP,TASK,ISR,RES,CNT,ALM,ST,MODE,EP,ACT os
```
*Every box is a container of the standard OS parameter definition; the numbers are the instances in the project file.*

The OS is configured with the containers of the AUTOSAR ECU-configuration
parameter definition for `Os` (SWS_OS chapter 10.2): `OsOS` for global settings,
`OsTask`, `OsIsr`, `OsResource`, `OsCounter`, `OsAlarm`, `OsScheduleTable`,
`OsApplication` and `OsAppMode`. Because the kernel is static (SWS_OS 7.1), this list
*is* the complete set of objects the OS will ever know. Schedule tables (7.3) and
OS-Applications (7.6) are AUTOSAR additions to OSEK; the scalability class (7.11)
decides whether memory protection and OS-Applications exist at all. The general
description of these objects is in the RTA-OS topic
([11_RTAOS](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/README.md),
planned note *Configuration objects*).

#### 2. In the Reference Package

##### The file
`NeoConf/NeoOs/Os/Os_EcucValues.arxml` (about 1.2 MB) holds the project's OS values. It
references the standard definition `/AUTOSAR_Os/EcucModuleDefs/Os` plus vendor
containers of RTA-OS, and it also carries the ECU-configuration containers the OS
depends on: six `EcucCoreDefinition` entries (core ids 0–5) and twelve
`EcucPartition` entries, one per OS-Application. A hand-maintained `Os_MemMap.h` sits
next to it.

##### Global settings (`OsOS`)
| Setting | Value | Meaning |
|---------|-------|---------|
| Number of cores | 6 | All six cores run the OS |
| Ticks per second | 1,000,000,000 | Hardware counters count nanoseconds |
| Default interrupt | `OS_UnusedISRHandler` | Catches unconfigured interrupt sources |

`OsOS` also holds the settings that decide what the kernel checks. A project chooses each
of them. The most far-reaching one is the **scalability class** (SWS_OS 7.11):

| Class | Main addition to the basic OS with schedule tables |
|-------|-------------------------------------------|
| SC1 | none |
| SC2 | timing protection |
| SC3 | OS-Applications, memory protection, service protection, trusted functions |
| SC4 | everything from SC2 and SC3 |

The other settings of this kind are switches: the status level (standard or extended error
checks; SC3 and SC4 always use the extended one), stack monitoring, and one switch per hook.
The hooks exist at two levels (SWS_OS 7.12). Start-up, shutdown and error hooks can be
global and can also belong to one OS-Application. The hooks around task switches and the
protection hook are only global.

About forty vendor options in `OsOS` and an `OsRTATarget` container tune the
generator, for example the metering of execution and elapsed time. The target container
names the port and its version 5.0.7 (note 06).

##### Objects
| Container | Count | Remark |
|-----------|-------|--------|
| `OsTask` | 97 | All basic tasks: no `OsEvent` exists, so no task waits |
| `OsIsr` | 80 | 55 category 2 (OS-aware), 25 category 1 (traps and one external interrupt) |
| `OsResource` | 14 | 12 standard (one RTE resource per OS-Application), 2 internal (cooperative groups) |
| `OsApplication` | 12 | Two per core (note 05) |
| `OsCounter` | 4 | `SystemTimer`, `AlarmTimer` (hardware, 1 ns); `Rte_TickCounter`, `Rte_TOutCounter` (software) |
| `OsAlarm` | 1 | An alarm can activate a task, set an event or call a callback |
| `OsScheduleTable` | 3 | `NeoTable_Drv`, `NeoTable_CalWup`, `NeoTable_Shutdown` |
| `OsAppMode` | 3 | `NEO_POWERTRAIN_OPERATION`, `NEO_CALIBRATION_WAKEUP`, `OSDEFAULTAPPMODE` |

Two tasks autostart: `NeoTask_C1_Q1_Ini` in powertrain operation and
`NeoTask_C0_Q1_CalWup_Ini` in calibration wake-up (note 13).

##### Tasks in numbers
Priorities run from 0 (background, init) to 22 (the shutdown 10 ms task). Most tasks allow
one activation; a few event-driven ones allow more (40 for `NeoTask_C5_Q1_OI`, 9 for
`NeoTask_Event_ModeSwitch`). Five tasks are non-preemptive (`OsTaskSchedule = NON`), all
others fully preemptive. The two internal resources `NeoRes_COOP_ASW0` and
`NeoRes_COOP_ASW5` make the slow application rasters of cores 0 and 5 cooperative
among themselves: a task holding an internal resource runs at the group's ceiling, so
the 20 ms task cannot preempt the 1000 ms task of the same group. The generated
`Os_Cfg.c` confirms it: the dispatch masks of the 50, 100, 200 and 1000 ms tasks of
core 0 reach up to the 20 ms task's level, and the schedule report lists the group
members with `NeoRes_COOP_ASW0` or `NeoRes_COOP_ASW5` instead of `Preemptive`.

##### Schedule tables
All three tables run on `SystemTimer` with a duration of 10,000,000 ticks, which is
10 ms at 1 ns per tick, and repeat. `NeoTable_Drv` has 12 expiry points (offsets
0, 1, 2, 2.5, 3 … 9 ms); the other two have fewer. Together they hold 18 expiry points
and 65 task activations. Synchronisation strategy is `NONE`: the tables follow the
local timer, not a global time (SWS_OS 7.4). The table contents are explained in
note 07.

> [!TIP]
> To read offsets, divide by 1,000,000: an offset of 2,500,000 ticks is 2.5 ms.

##### What is not in this file
The OS tool does not read this file directly. The scheduling extension exports
`_neoout/neo_OsArSchedExtn_OsConfigExport_EcucValues.arxml`, which differs in two ways:
every cyclic task gains an `OsTaskPeriod` (0.001 s for the 1 ms tasks, 0.0025 s for
the 2.5 ms task …), and the objects the RTE needs are added — two more counters and two
more alarms for RTE time-outs, so the kernel finally has 6 counters and 3 alarms
(note 09). The generated header confirms the result: 97 tasks, 55 OS-level ISRs,
12 standard resources, 6 counters, 3 alarms, 3 schedule tables, 0 events, 0 spinlocks.

#### 3. Worked Example
Reading one task container, `NeoTask_C1_Q1_1ms`, in the export:

| Parameter | Value | Read as |
|-----------|-------|---------|
| `OsTaskPriority` | 13 | High: on core 1 only the shutdown task (20) is higher |
| `OsTaskPeriod` | 0.001 | Added by the export; information for the RTE, not for the kernel (SWS_OS 10.2.31) |
| `OsTaskSchedule` | FULL | Preemptive |
| `OsTaskActivation` | 1 | A second activation while it runs is an error |
| `OsTaskCanCallSchedule` | true | Vendor-allowed rescheduling point |
| `OsTaskAccessingApplication` | list of OS-Applications | Who may use this task in OS calls (note 05) |

The owning OS-Application is not in the task container: it is the reverse reference
`OsAppTaskRef` in `NeoApp_1_Q_1`.

#### 4. Elsewhere
| Concept | AUTOSAR ARXML | OSEK OIL (Trampoline, Erika) |
|---------|---------------|------------------------------|
| Global settings | `OsOS` container | `OS` object |
| Task | `OsTask` + reverse ref from `OsApplication` | `TASK` with `PRIORITY`, `SCHEDULE`, `ACTIVATION` |
| Cyclic activation | `OsScheduleTable` or `OsAlarm` | `ALARM` with `CYCLETIME` |
| Protection | `OsApplication`, scalability class | Not in plain OSEK |

The values are tool-neutral: the same container set can be generated from a much
smaller text source, as long as owning OS-Applications and counter time bases are
kept consistent.

**Related**
- [01 OS package tour](01_os_package_tour.md) · [05 OS applications per core](05_os_applications_per_core.md) · [09 From schedule to configuration values](09_from_schedule_to_configuration_values.md)
- [NeoOs atlas page](../../18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md)
- General: [AUTOSAR ECU configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
