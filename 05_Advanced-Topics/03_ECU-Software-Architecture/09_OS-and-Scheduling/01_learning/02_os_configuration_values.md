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
- Which containers of the AUTOSAR OS parameter definition does a project fill, and how do you count the objects?
- Which protection features does each scalability class of the AUTOSAR OS bring?
- Which ISRs does the generated header count, category 1 or category 2?
- Which hooks does the OS know, globally and per OS-Application?
- What does the time base of the counters (ticks per second) mean for schedule-table offsets?
- Which values are *not* in this file but only in the exported configuration?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    OS["Os module values"] --> OSOS["OsOS: cores, class, hooks"]
    OS --> APP["OsApplication x4"]
    OS --> TASK["OsTask x21"]
    OS --> ISR["OsIsr x15"]
    OS --> RES["OsResource x5"]
    OS --> CNT["OsCounter x3"]
    OS --> ALM["OsAlarm x2"]
    OS --> ST["OsScheduleTable x2"]
    OS --> MODE["OsAppMode x2"]
    ST --> EP["expiry points"]
    EP --> ACT["task activations"]
    APP -.->|"owns"| TASK
    APP -.->|"owns"| ISR
    classDef os fill:#e0e0e0,stroke:#333
    class OS,OSOS,APP,TASK,ISR,RES,CNT,ALM,ST,MODE,EP,ACT os
```
*Every box is a container of the standard OS parameter definition; the numbers belong to the invented training project of part 2.*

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
`NeoConf/NeoOs/Os/Os_EcucValues.arxml` holds the project's OS values. It
references the standard definition `/AUTOSAR_Os/EcucModuleDefs/Os` plus vendor
containers of RTA-OS, and it also carries the ECU-configuration containers the OS
depends on: six `EcucCoreDefinition` entries (core ids 0–5) and one
`EcucPartition` entry per OS-Application. A hand-maintained `Os_MemMap.h` sits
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

Vendor options in `OsOS` and an `OsRTATarget` container tune the
generator, for example the metering of execution and elapsed time. The target container
names the port and its version 5.0.7 (note 06).

##### Objects
Each object is one container, so you can count the objects in the file: the number of `OsTask`
containers is the number of tasks. The notes of this topic use one **invented** training project with
three cores, called X, Y and Z. A letter stands where a real name has the core number, as in `NeoTask_CX_Q1_1ms`. The
project is much smaller than a real engine controller and shows only the structure:

| Container | Training project (invented) | Remark |
|-----------|-------|--------|
| `OsTask` | 21 | All basic tasks: without an `OsEvent` no task can wait |
| `OsIsr` | 15 | 10 category 2 (OS-aware), 5 category 1 (they bypass the OS, for example traps) |
| `OsResource` | 5 | 4 standard (one RTE resource per OS-Application), 1 internal (a cooperative group) |
| `OsApplication` | 4 | Two on core Y, one each on cores X and Z (note 05) |
| `OsCounter` | 3 | `SystemTimer`, `AlarmTimer` (hardware, 1 ns); `Rte_TickCounter` (software) |
| `OsAlarm` | 2 | An alarm can activate a task, set an event or call a callback |
| `OsScheduleTable` | 2 | `NeoTable_Drv`, `NeoTable_Shutdown` |
| `OsAppMode` | 2 | `NEO_POWERTRAIN_OPERATION`, `OSDEFAULTAPPMODE` |

Each application mode can have its own autostart task (note 13).

##### Tasks in numbers
The training project gives each kind of task one priority (invented numbers, larger is more urgent):

| Task | Priority | Task | Priority |
|------|---------:|------|---------:|
| shutdown | 12 | 10 ms | 6 |
| 1 ms | 10 | 20 ms | 3 |
| 2 ms | 9 | 100 ms | 2 |
| engine-synchronous | 8 | 1000 ms | 1 |
| 5 ms | 7 | background, init | 0 |

Most tasks allow one activation; event-driven ones can allow more. In the training project the two
engine-synchronous tasks allow two. The three init tasks are non-preemptive (`OsTaskSchedule = NON`), all
others fully preemptive. An internal resource such as `NeoRes_COOP_ASW0` makes the slow application
rasters of one core cooperative among themselves: a task holding an internal resource runs at the group's
ceiling, so the 20 ms task cannot preempt the 1000 ms task of the same group. The generated
`Os_Cfg.c` shows it: the dispatch masks of the slower group members reach up to the 20 ms task's level, and
the schedule report lists the group members with the name of the resource instead of `Preemptive`.

##### Schedule tables
The schedule tables run on `SystemTimer`. In the training project `NeoTable_Drv` has a duration of
10,000,000 ticks, which is 10 ms at 1 ns per tick, and repeats. It has ten expiry points, at offsets
0, 1, 2 … 9 ms. The synchronisation strategy of a table decides which time it follows: with `NONE` it is the
local timer, otherwise a global time (SWS_OS 7.4). The table contents are explained in
note 07.

> [!TIP]
> To read offsets, divide by 1,000,000: an offset of 2,500,000 ticks is 2.5 ms.

##### What is not in this file
The OS tool does not read this file directly. The scheduling extension exports
`_neoout/neo_OsArSchedExtn_OsConfigExport_EcucValues.arxml`, which differs in two ways:
every cyclic task gains an `OsTaskPeriod` (0.001 s for a 1 ms task, 0.0025 s for
a 2.5 ms task …), and the objects that the RTE needs for time-outs are added. In the training project these are
one more counter and two more alarms, so the kernel finally has 4 counters and 4 alarms
(note 09). The generated header confirms the result: 21 tasks, 10 OS-level ISRs,
4 standard resources, 4 counters, 4 alarms and 2 schedule tables. It counts neither the category 1
ISRs nor the internal resource.

#### 3. Worked Example
Reading one task container of the training project, `NeoTask_CX_Q1_1ms`, in the export:

| Parameter | Value | Read as |
|-----------|-------|---------|
| `OsTaskPriority` | 10 | High: on core X only the shutdown task (12) is higher |
| `OsTaskPeriod` | 0.001 | Added by the export; information for the RTE, not for the kernel (SWS_OS 10.2.31) |
| `OsTaskSchedule` | FULL | Preemptive |
| `OsTaskActivation` | 1 | A second activation while it runs is an error |
| `OsTaskCanCallSchedule` | true | Vendor-allowed rescheduling point |
| `OsTaskAccessingApplication` | list of OS-Applications | Who may use this task in OS calls (note 05) |

The owning OS-Application is not in the task container: it is the reverse reference
`OsAppTaskRef` in `NeoApp_X_Q_1`.

#### 4. Elsewhere
| Concept | AUTOSAR ARXML | OSEK OIL (Trampoline) |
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
