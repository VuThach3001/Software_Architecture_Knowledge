---
id: rtos-basics-n-02-rate-monotonic-and-rasters
title: "Rate monotonic and rasters"
kind: concept
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.3.1, 7.9.2, 10.2.31" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.1, 4.2.2.8" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsTaskPriority, NeoTable_Drv, NeoRes_COOP_ASW0] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c", symbols: [NEO_OSSHELL_RELOAD_VAL_R20MS_CTR] }
status: reviewed
---

# Cornell Notes

## Topic: Rate monotonic and rasters

### Cue Column
- What does the rate-monotonic rule say, and under which assumptions is it optimal?
- What is the Liu and Layland utilisation bound, and why is passing it sufficient but not necessary?
- When is deadline-monotonic the better rule?
- What is a raster, and why do ECUs group work into a few standard periods?
- What is a hyperperiod, and how long must a schedule table be to hold a set of rasters?
- How does a multicore AUTOSAR OS apply fixed priorities: per core or globally?
- Where do real projects deviate from a pure rate-monotonic order, and why?

### Notes Section

#### 1. Essence

![Animated timeline: four periodic tasks with periods 1, 2, 5 and 10 ms on one core under rate-monotonic priorities; the 10 ms task is preempted repeatedly and completes at 7 ms](assets/02_rate_monotonic_and_rasters-preemptive-timeline.svg)
*Rate monotonic on one core over one 10 ms hyperperiod. Shorter periods have higher priority, so the 10 ms task runs only in the gaps and finishes at 7.0 ms; the cursor steps one millisecond at a time and outlines the jobs of that slot.*

**The rule.** Give each periodic task a fixed priority by its period: the shorter the
period, the higher the priority. Liu and Layland (1973) proved that for independent
periodic tasks on one processor, with deadlines equal to periods and full preemption, this
*rate-monotonic* (RM) assignment is optimal among fixed-priority assignments: if any fixed
order meets all deadlines, RM does too. They also gave a simple test. With $n$ tasks of
execution time $C_i$ and period $T_i$, all deadlines are met if

$$U = \sum_{i=1}^{n} \frac{C_i}{T_i} \le n\left(2^{1/n} - 1\right)$$

The bound is 82.8 % for two tasks, 75.7 % for four and tends to $\ln 2 \approx 69.3\,\%$
for many. It is *sufficient*, not necessary: many task sets above it still meet every
deadline, and the exact answer comes from response-time analysis
([note 03](03_timing_and_response_time.md)). When the periods are harmonic (each divides
the next), RM can use the processor up to 100 % (well-known result, to verify the
original reference).

**Deadline monotonic.** If a deadline is shorter than the period — a task must finish
2 ms after an event although events arrive every 10 ms — order by deadline instead.
Leung and Whitehead (1982) showed this *deadline-monotonic* order is optimal for
constrained deadlines; RM is the special case where deadline equals period.

**Rasters.** Engine and chassis software does not give every function its own period. It
uses a short list of standard periods — *rasters* — and puts every function of the same
period into one task. In AUTOSAR the function is a runnable with a `TimingEvent`. The RTE
generator writes the task bodies from the runnable-to-task mapping (SWS_RTE 4.2.2.1). It
must reject a `TimingEvent` whose period is not an integer multiple of the task's
`OsTaskPeriod`, when the task has one (SWS_RTE 4.2.2.8, SWS_Rte_CONSTR_09123). `OsTaskPeriod` is information for
the RTE only; the OS does not use it (SWS_OS 10.2.31). A raster task set is RM by
construction when priorities fall as periods grow.

```mermaid
flowchart LR
    R1["runnables, period 1 ms"] --> T1["1 ms task, highest raster priority"]
    R2["runnables, period 2 ms"] --> T2["2 ms task"]
    R10["runnables, period 10 ms"] --> T10["10 ms task"]
    R100["runnables, period 100 ms"] --> T100["100 ms task, low priority"]
    T1 --> P["fixed-priority preemptive scheduler, one per core"]
    T2 --> P
    T10 --> P
    T100 --> P
    BG["background task, priority 0"] --> P
    classDef app fill:#cfe8ff,stroke:#333
    classDef os fill:#e0e0e0,stroke:#333
    class R1,R2,R10,R100 app
    class T1,T2,T10,T100,BG,P os
```
*Rasters turn many runnables into few tasks; the period of the raster decides the task's priority.*

**Hyperperiod and offsets.** The pattern of releases repeats after the least common
multiple of all periods, the *hyperperiod*. A schedule table whose duration equals the
hyperperiod of the fast rasters can hold all their releases as expiry points
(SWS_OS 7.3.1). Expiry points need not all sit at offset 0: spreading releases over the
cycle lowers the peak load, as long as each raster keeps its period.

**Multicore.** AUTOSAR OS schedules each core on its own: the priority rules apply per
core, tasks never migrate, and a low-priority task on one core may run while a
high-priority task runs on another (SWS_OS 7.9.2, SWS_Os_00569). So RM is applied per core
(*partitioned* scheduling); the task-to-core mapping is a design decision made beforehand.

#### 2. In the Reference Package

The priorities are in `NeoConf/NeoOs/Os/Os_EcucValues.arxml` (larger is higher). The numbers here belong to the
**invented** training project of [OS configuration values](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md):

| Raster | Core X task | Prio | Core Y task | Prio |
|---|---|---|---|---|
| 1 ms | `NeoTask_CX_Q1_1ms` | 10 | — | — |
| 2 ms | `NeoTask_CX_Q1_2ms` | 9 | — | — |
| engine-synchronous | — | — | `NeoTask_SyncS0` | 8 |
| 5 ms | `NeoTask_CX_Q1_5ms` | 7 | — | — |
| 10 ms | `NeoTask_CX_Q1_10ms` | 6 | `NeoTask_CY_Q1_10ms`, `NeoTask_CY_C1_10ms` | 6 |
| 20 / 100 / 1000 ms | — | — | `NeoTask_CY_Q1_<raster>` | 3 / 2 / 1 |
| background | `NeoTask_CX_Q1_Bg` | 0 | `NeoTask_CY_Q1_Bg` | 0 |

- Raster tasks follow RM, but not every task has a period. The
  engine-synchronous tasks have none: their deadline is a crank segment, which gets shorter with
  the engine speed. So they are placed by deadline, here above the 5 ms raster. Shutdown tasks
  take the top, because nothing may delay them.
- Two tasks may also share one priority, like the two 10 ms tasks of core Y. They run in activation
  order (SWS_OS 7.9.2).
- The fast rasters 1, 2, 5 and 10 ms all divide 10 ms, so a table of 10 ms can hold all their
  releases. In the reference package this is `NeoTable_Drv`. The slow rasters come from
  counters in one fast periodic task (`neo_OsShell_ModeM_Cfg.c`). The reload value is the raster divided by
  the period of that task: with a 10 ms task, 100 for the 1000 ms raster.
  The hyperperiod of all rasters is 1000 ms.
- The slow rasters of a core can share an internal resource such as `NeoRes_COOP_ASW0`, so among
  themselves they behave non-preemptively while faster rasters still preempt them.

Deeper: [processes and rasters](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)
(offsets and spreading), [rate division inside a task](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/11_rate_division_inside_a_task.md)
and [engine-synchronous tasks](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md).

#### 3. Worked Example

The task set of the animation (illustrative numbers):

| Task | $T_i$ | $C_i$ | $C_i/T_i$ | RM priority |
|---|---|---|---|---|
| τ1 | 1 ms | 0.2 ms | 0.20 | 4 (highest) |
| τ2 | 2 ms | 0.4 ms | 0.20 | 3 |
| τ3 | 5 ms | 1.0 ms | 0.20 | 2 |
| τ4 | 10 ms | 2.0 ms | 0.20 | 1 |

$U = 0.80$, above the four-task bound of 0.757, so the Liu and Layland test cannot decide.
The periods are not fully harmonic (2 does not divide 5), so the 100 % result does not
apply either. Simulating one hyperperiod (10 ms, with all tasks released together at 0 —
the worst case for fixed priorities) shows every job finishes in time: τ4 ends at 7.0 ms.
[Note 03](03_timing_and_response_time.md) gets the same 7.0 ms by calculation.

> [!TIP]
> If a raster is close to its limit, an alternative to raising its priority is moving
> some of its runnables to a slower raster or to another core: the bound is per core.

#### 4. Elsewhere

| System | Priority scale | Periodic release |
|---|---|---|
| OSEK / AUTOSAR OS | 0 lowest, larger is higher; per core | schedule table or alarm activates a basic task |
| FreeRTOS | 0 (idle) to `configMAX_PRIORITIES - 1`, larger is higher | task loops on `vTaskDelayUntil` |
| Zephyr | lower number is higher; negative numbers are cooperative | `k_timer` or a thread loop with `k_sleep` |
| Linux `SCHED_FIFO` | 1 to 99, larger is higher | `clock_nanosleep` with an absolute time |
| AUTOSAR Adaptive | POSIX policy and priority per process from its manifest (to verify) | application loop |

Earliest-deadline-first, the dynamic-priority alternative from the same Liu and Layland
paper, reaches 100 % utilisation for implicit deadlines. Static ECUs still prefer fixed
priorities: overload hits the lowest priorities first, and priorities map directly to the
OS configuration.

**Related**
- [01 RTOS objects](01_rtos_objects.md) · [03 Timing and response time](03_timing_and_response_time.md)
- General: [OS fundamentals](../../../01_OS-Fundamentals/README.md) · [AUTOSAR timing and multicore](../../../../19_AUTOSAR/18_Timing-and-Multicore/README.md)
- Specific: [Runtime and stack measurement](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
