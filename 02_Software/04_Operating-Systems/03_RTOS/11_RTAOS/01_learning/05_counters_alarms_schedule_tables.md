---
id: rtaos-n-05-counters-alarms-schedule-tables
title: Counters, alarms and schedule tables
kind: flow
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "2.1, 7.1.2, 7.2, 7.3, 7.4, 7.9.25, 10.2.2, 10.2.3, 10.2.4, 10.2.5, 10.2.6, 10.2.7, 10.2.8, 10.2.13, 10.2.23, 10.2.24" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [SystemTimer, AlarmTimer, Rte_TickCounter, Rte_TOutCounter, NeoAlarm_NeoMo, NeoTable_Drv, NeoTable_CalWup, NeoTable_Shutdown] }
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c_tpl", symbols: [StartScheduleTableRel] }
status: draft
---

# Cornell Notes

## Topic: Counters, alarms and schedule tables

### Cue Column
- What is the difference between a hardware and a software counter?
- What can an alarm do when it expires, and which of those actions is limited to SC1?
- What is an expiry point, and which constraints apply to its offset and delays?
- What happens at the end of a repeating schedule table, and at the end of a single-shot one?
- How do implicit and explicit synchronisation differ?
- Why may a schedule table not run on a counter of another core?

### Notes Section

#### 1. Essence

![Six numbered steps from a timer compare match through counter, schedule-table expiry point, task activation and scheduler decision to the task running, above a 10 ms table timeline](assets/05_counters_alarms_schedule_tables-tick-to-task.svg)

*Every time-driven activation in an AUTOSAR OS is this chain: a tick moves a counter, a table or alarm on that counter fires, a task becomes ready, and priority decides when it runs.*

**Counters** are the OS's only notion of time. A counter counts ticks; it does not know
seconds unless the configuration says so (`OsSecondsPerTick`). SWS_OS 2.1 defines two kinds:

| | Hardware counter | Software counter |
|---|---|---|
| Advanced by | A timer peripheral; the OS reads its value | Code calling `IncrementCounter` (or an alarm action) |
| Typical tick | Timer resolution, e.g. 1 ns or 1 µs | Whatever the caller's period is, e.g. 1 ms |
| Cost | Typically one interrupt per *due* expiry (the OS programs the next match), not per tick — implementation practice, not an SWS_OS rule | One call per tick |

Each counter has `OsCounterMaxAllowedValue` (it wraps to 0 after it), `OsCounterMinCycle`
(smallest allowed cycle of an alarm on it) and `OsCounterTicksPerBase` (10.2.13). The OS sets
up and owns the timers it uses directly, unless the GPT driver owns them (SWS_Os_00374), and
presents hardware timer values so that they start at 0 and count up to the modulus
(SWS_Os_00384). `GetCounterValue` and `GetElapsedValue` make any counter a free-running time
base for measurements (SWS_OS 7.2).

**Alarms** come from OSEK. An alarm is a single timed action bound to one counter: it expires
after a relative (`SetRelAlarm`) or absolute (`SetAbsAlarm`) tick value, optionally again every
*cycle* ticks. Its action is one of: activate a task, set an event, call a callback, or
increment another (software) counter (10.2.2, 10.2.4, 10.2.5, 10.2.7, 10.2.8). Callbacks are allowed only in SC1, because
they cannot be protected cheaply (SWS_Os_00242); counter cascading is an AUTOSAR addition
(SWS_Os_00301). Alarms can autostart per application mode, relative or absolute (10.2.6).

**Schedule tables** (SWS_OS 7.3) solve a problem of alarm sets: keeping several alarms in step
when one of them is changed at run time. A table bundles a fixed set of **expiry points**. Each
point has an offset in ticks from the table start and a non-empty set of actions — task
activations and event settings (SWS_Os_00401–00407). Rules worth remembering:

- offsets are unique, so the points are totally ordered (SWS_Os_00442); the initial offset is 0
  or between `OsCounterMinCycle` and `OsCounterMaxAllowedValue`, and so is every delay between
  adjacent points (00443, 00408);
- one tick of the counter is one tick of the table, and each table runs on exactly one counter
  (00409, 00411);
- at one point, all task activations happen before all event settings (00412), so "activate
  then set event" never fails by chance;
- a **single-shot** table stops *Final Delay* ticks after its last point; a **repeating** table
  starts again after Final Delay plus Initial Offset (00009, 00194).

```mermaid
stateDiagram-v2
    [*] --> STOPPED
    STOPPED --> RUNNING: StartScheduleTableAbs / Rel
    RUNNING --> STOPPED: StopScheduleTable or single-shot end
    STOPPED --> NEXT: NextScheduleTable on a running table
    NEXT --> RUNNING: previous table ends
    NEXT --> STOPPED: StopScheduleTable
```
*A table waiting in NEXT starts only when the current table has processed its final point and Final Delay (SWS_Os_00414).*

`StartScheduleTableAbs(T, s)` processes the initial point when the counter equals
s + Initial Offset; `StartScheduleTableRel(T, o)` when it equals now + o + Initial Offset
(SWS_OS 7.3.2.5). Tables autostart only after autostart tasks and alarms (SWS_Os_00510).

**Synchronisation** (SWS_OS 7.4) keeps expiry points on absolute counter values — for example
crank angle in engine control, or a network's global time. *Implicit*: the driving counter *is*
the time to follow; the table's duration must equal the counter's modulus and it may only be
started absolute (SWS_Os_00429, 00430). *Explicit*: the table runs on a local counter, and the
application reports the global time with `SyncScheduleTable`; the OS then shortens or lengthens
the delays of adjustable expiry points (by at most their configured `MaxShorten`/`MaxLengthen`)
until the deviation is gone, and reports the table as synchronous while the deviation is within
`OsScheduleTblExplicitPrecision` (SWS_Os_00417–00421).

> [!NOTE]
> On multicore, a counter may only be advanced by its own core, and alarms and schedule
> tables may only use a counter of their own core (SWS_Os_00629–00631).

#### 2. In the Reference Package
In `NeoConf/NeoOs/Os/Os_EcucValues.arxml`:

| Object | Values |
|---|---|
| `SystemTimer`, `AlarmTimer` | `HARDWARE`, 1E-09 s per tick (1 ns), max value 4,294,967,295 |
| `Rte_TickCounter`, `Rte_TOutCounter` | `SOFTWARE`, 0.001 s per tick, max value 65,535 |
| `NeoAlarm_NeoMo` (the only alarm) | on `AlarmTimer`, activates a monitoring task |
| `NeoTable_Drv` | `SystemTimer`, duration 10,000,000 ticks (10 ms), repeating; 12 expiry points at 0, 1, 2, 2.5, 3, 4, 5, 6, 7, 7.5, 8 and 9 ms with 58 task activations |
| `NeoTable_CalWup`, `NeoTable_Shutdown` | same counter and duration, repeating; 5 and 1 expiry points (6 and 1 activations) |
| Synchronisation | `NONE` for all three: they follow the local timer |

No table and no alarm autostarts; the OS shell's mode-management code starts the drive table with
`StartScheduleTableRel` (`NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c_tpl`). How the 10 ms table produces
the 1 ms to 1000 ms rasters, and how the shell drives the two hardware counters, is explained in
[Processes and rasters](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md),
[Target port layer](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/06_target_port_layer.md)
and [Init, shutdown and special tasks](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/13_init_shutdown_and_special_tasks.md).

#### 3. Worked Example
*How long until a 1 ns, 32-bit hardware counter wraps?* The modulus is
$\text{OsCounterMaxAllowedValue} + 1 = 2^{32}$ ticks, so

$$T_{wrap} = 2^{32} \times 1\,\text{ns} \approx 4.295\,\text{s}.$$

A repeating table of 10,000,000 ticks therefore does *not* restart at the same counter value
each time: 4.295 s is not a multiple of 10 ms. That is harmless here, because offsets count from
each table start, not from counter zero. It is exactly why SWS_OS 7.4.1 needs synchronisation
when points must sit on absolute counter values — and why an implicitly synchronised table must
have a duration equal to the counter modulus (SWS_Os_00429). An offset of 2,500,000 ticks is
2.5 ms; the delay from 2 ms to 2.5 ms is 500,000 ticks, well above `OsCounterMinCycle` = 1.

#### 4. Elsewhere
| Kernel | Time base | Periodic activation |
|---|---|---|
| AUTOSAR OS | Counters (hardware or software), alarms, schedule tables | Expiry points; synchronisation built in |
| FreeRTOS | One tick interrupt, `configTICK_RATE_HZ` | Software timers run by a timer service task; `vTaskDelayUntil` |
| Zephyr | System clock, optionally tickless | `k_timer` with period; `k_sleep` |
| Linux | High-resolution timers | `timerfd`, `clock_nanosleep` with `TIMER_ABSTIME` |

Only the AUTOSAR model offers a static, analysable table of activations with a defined order
inside one tick and a way to lock it to an external time base.

**Related**
- [02 Configuration objects](02_configuration_objects.md) · [04 Tasks, ISRs and resources](04_tasks_isrs_resources.md) · [07 Multicore and IOC](07_multicore_and_ioc.md)
- Rasters in general: [RTOS basics](../../01_RTOS-Basics/README.md)
- Specific side: [Processes and rasters](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
