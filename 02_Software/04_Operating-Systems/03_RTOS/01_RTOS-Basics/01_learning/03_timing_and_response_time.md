---
id: rtos-basics-n-03-timing-and-response-time
title: "Timing and response time"
kind: concept
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "2.1, 7.7.2.1, 7.7.2.2, 7.11" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt/neo_OsMeasmt_TaskRespTime.c", symbols: [neo_OsMeasmt_TaskRespTime_Mon, Os_GetTaskActivationTime, Os_Cbk_GetStopwatch] }
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt/neo_OsMeasmt_CoreLoad.c", symbols: [neo_OsMeasmt_GetCoreLoadInfo_Proc] }
    - { package: NeoOs, path: "_neoout/neo_OsArSchedExtn_Report.html", symbols: [neo_OsArSchedExtn_RespTimeMeasAfterRteCopy] }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsTaskActivation] }
status: reviewed
---

# Cornell Notes

## Topic: Timing and response time

### Cue Column
- What is the difference between execution time, response time and deadline?
- Which three factors decide whether a task meets its deadline under fixed priorities?
- How does response-time analysis compute a worst case, and why does it iterate?
- What is the blocking term, and what bounds it under a priority ceiling protocol?
- What is jitter, and where does it come from in a raster system?
- Why does AUTOSAR OS supervise execution budgets and arrival rates instead of deadlines?
- How does the reference package measure response time and core load?

### Notes Section

#### 1. Essence

```mermaid
gantt
    title One job of a low-priority task, preempted once (illustrative)
    dateFormat x
    axisFormat %L
    section High task
    runs                    :h1, 2, 4
    section Low task
    runs                    :l1, 0, 2
    preempted               :done, l2, 2, 4
    runs again, completes   :l3, 4, 7
    section Low task timing
    response time 7 units   :crit, r1, 0, 7
    deadline at 10 units    :milestone, d1, 10, 0d
```
*Execution time counts only the bars where the low task runs (2 + 3 = 5 units); response time runs from release at 0 to completion and includes the preemption (7 units).*

**The vocabulary.** SWS_OS defines the terms this note uses (SWS_OS 2.1, my wording):

| Term | Meaning |
|---|---|
| Execution time | net time a task spends running, without the preemptions by others |
| Response time | from being made ready to the specified response; includes all preemptions |
| Deadline | when the task must reach that point, measured from its triggering stimulus |
| Inter-arrival time | time between two successive releases of a task or ISR |
| Time frame | the minimum inter-arrival time the OS enforces |
| WCET | the longest possible execution time |

Two terms from general real-time practice complete it. **Jitter** is the variation of a
time that should be constant: *release jitter* when activations do not come exactly one
period apart, *response jitter* when completion times wander from job to job. **Core
load** is the share of a measuring window in which the core runs anything other than the
idle or background task.

**What decides a deadline.** In a fixed-priority preemptive OS, three things decide
whether a task or ISR meets its deadline (SWS_OS 7.7.2.1): the execution times of all
tasks and ISRs, the *blocking* a task suffers from lower-priority work that holds shared
resources or disables interrupts, and the arrival rate of higher-priority work.

**Response-time analysis.** Joseph and Pandya (1986) turned this into a calculation. The
worst case for task $i$ comes when it is released together with every higher-priority
task (the *critical instant*, from Liu and Layland 1973). Its response time $R_i$ is its
own execution time, plus blocking $B_i$, plus every higher-priority job that arrives before
it finishes:

$$R_i = C_i + B_i + \sum_{j \in hp(i)} \left\lceil \frac{R_i}{T_j} \right\rceil C_j$$

$R_i$ appears on both sides, so it is solved by iteration: start with
$R_i = C_i + B_i + \sum C_j$, put the result back in, and stop when it no longer changes
(schedulable if $R_i \le D_i$) or exceeds the deadline (not schedulable). The extended form
with blocking and release jitter is usually cited from Audsley, Burns, Richardson, Tindell
and Wellings (1993): with jitter $J_j$, the ceiling becomes $\lceil (R_i + J_j)/T_j \rceil$
(to verify the exact form in the paper).

**Blocking.** With the priority ceiling of OSEK resources a task can be blocked at most
once per job, for the longest critical section of a lower-priority task that uses a
resource whose ceiling is at least the task's priority (Sha, Rajkumar and Lehoczky 1990
for the protocol family; to verify the OSEK variant's exact bound). Short critical
sections therefore keep $B_i$ small.

**Why AUTOSAR does not watch deadlines.** A missed deadline shows *where* a timing fault
becomes visible, not *who* caused it: a correct low-priority task can miss its deadline
because an unrelated higher task ran too long or arrived too early (SWS_OS 7.7.2.1). AUTOSAR
OS therefore guards the three factors directly. An execution budget limits each task and
category 2 ISR. A lock budget limits how long resources are held or interrupts are
suspended. A time frame limits arrivals. Each violation calls the `ProtectionHook`
(SWS_OS 7.7.2.2). Timing protection belongs to scalability classes 2 and 4 (SWS_OS 7.11).

```mermaid
flowchart LR
    F1["execution time too long"] --> EB["execution budget"]
    F2["resource held or interrupts locked too long"] --> LB["lock budget"]
    F3["arrivals too frequent"] --> TF["time frame"]
    EB --> PH["ProtectionHook"]
    LB --> PH
    TF --> PH
    classDef os fill:#e0e0e0,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class F1,F2,F3 svc
    class EB,LB,TF,PH os
```
*Each factor of the response time has its own guard in AUTOSAR OS timing protection; none of them waits for the deadline.*

#### 2. In the Reference Package

The package `NeoOs` contains its own measuring part, `neo_OsMeasmt`. Measuring is not the same as
protecting. A measured time tells the developer how much margin is left. It does not stop a task.

- **Response time.** `neo_OsMeasmt_TaskRespTime_Mon` subtracts the task's activation time
  (`Os_GetTaskActivationTime`) from the current stopwatch (`Os_Cbk_GetStopwatch`). That is the
  SWS_OS response time, preemptions included.
- **Where the job ends.** The scheduling report shows
  `neo_OsArSchedExtn_RespTimeMeasAfterRteCopy` set to TRUE: the measurement moves to the task
  end hook, after the RTE's copy operations, so their time is counted too. Always check this point
  before you compare two measurements.
- **Core load.** `neo_OsMeasmt_GetCoreLoadInfo_Proc` in `neo_OsMeasmt_CoreLoad.c` computes it per
  core from the time the core spends idle. In a window of 100 ms with 40 ms idle, both invented,
  the load is (100 − 40) / 100 = 60 %.
- **Activation limit.** 87 of the 97 tasks have a limit of 1, so an activation that arrives while
  the previous job is still running is refused, not queued.

Whether a project also uses the timing protection of part 1 follows from the scalability class that
it chooses.

Deeper: [runtime and stack measurement](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md),
how lost activations stretch divided runnables in
[rate division inside a task](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/11_rate_division_inside_a_task.md),
and segment deadlines in [engine-synchronous tasks](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md).

#### 3. Worked Example

The task set of [note 02](02_rate_monotonic_and_rasters.md): periods 1, 2, 5, 10 ms;
execution times 0.2, 0.4, 1.0, 2.0 ms; deadlines equal periods. For τ4 (lowest):

| Step | $\lceil R/1\rceil \cdot 0.2$ | $\lceil R/2\rceil \cdot 0.4$ | $\lceil R/5\rceil \cdot 1.0$ | New $R_4$ |
|---|---|---|---|---|
| start | 0.2 | 0.4 | 1.0 | 2.0 + 1.6 = 3.6 |
| R = 3.6 | 0.8 | 0.8 | 1.0 | 4.6 |
| R = 4.6 | 1.0 | 1.2 | 1.0 | 5.2 |
| R = 5.2 | 1.2 | 1.2 | 2.0 | 6.4 |
| R = 6.4 | 1.4 | 1.6 | 2.0 | 7.0 |
| R = 7.0 | 1.4 | 1.6 | 2.0 | 7.0, converged |

$R_4 = 7.0$ ms $\le 10$ ms: schedulable, exactly the completion time in the animation of
note 02. The others: $R_1 = 0.2$, $R_2 = 0.6$, $R_3 = 1.8$ ms. Now let τ4 hold a resource
shared with τ3 for 0.3 ms: $B_3 = 0.3$ and $R_3$ grows to 2.7 ms, still below 5 ms.

> [!WARNING]
> The analysis is only as good as the $C_i$ fed into it. Measured maxima are not WCETs:
> a run on the bench may never hit the longest path. Use static WCET analysis or margins.

#### 4. Elsewhere

| Need | AUTOSAR OS | FreeRTOS | Zephyr | Linux |
|---|---|---|---|---|
| Enforce execution time | execution budget, SC2/SC4 | none in the kernel | none in the kernel (to verify) | `SCHED_DEADLINE` runtime budget |
| Measure run time | stopwatch and hooks (vendor) | `configGENERATE_RUN_TIME_STATS` | thread analyzer, tracing | `perf`, ftrace |
| Measure latency | trace callbacks, tracer tools | trace macros, trace viewers | tracing subsystem | `cyclictest` from rt-tests |
| Describe timing | TPS_TimingExtensions | — | — | — |

AUTOSAR also has a template for writing timing requirements down (end-to-end latencies,
event chains); see [AUTOSAR timing and multicore](../../../../19_AUTOSAR/18_Timing-and-Multicore/README.md).

**Related**
- [01 RTOS objects](01_rtos_objects.md) · [02 Rate monotonic and rasters](02_rate_monotonic_and_rasters.md)
- General: [OS fundamentals](../../../01_OS-Fundamentals/README.md) · [RTA-OS](../../11_RTAOS/README.md)
- Specific: [Reading the schedule report](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/15_reading_the_schedule_report.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
