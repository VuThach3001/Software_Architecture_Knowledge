---
id: ecu-os-and-scheduling-n-11-rate-division-inside-a-task
title: "Rate division inside a task"
kind: concept
packages: [Rte, NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.8, 4.2.3.2" }
    - { release: R19-11, document: SWS_OS, section: "10.2.31" }
  code:
    - { package: Rte, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c", symbols: [Rte_RECount_NeoTask_C1_Q1_1ms_divby10_0] }
    - { package: Rte, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_1ms.c" }
    - { package: NeoOs, path: "_neoout/neo_OsArSchedExtn_RasterCnt_Cfg.c", symbols: [neo_OsArSchedExtn_CntrNeoTask_C1_Q1_1ms_Proc] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c", symbols: [neo_OsShell_ActivateLongPeriodTasks] }
status: reviewed
---

# Cornell Notes

## Topic: Rate division inside a task

### Cue Column
- How can a 10 ms runnable live in a 1 ms task?
- What does the RTE generator need to know to build a divider?
- What do the `Rte_RECount_<task>_divbyN_k` variables look like and when do they change?
- Which runnables in the reference package are divided, and by how much?
- How do the scheduling extension's raster counters differ from rate dividers?
- What happens to divided runnables if the task skips an activation?

### Notes Section

#### 1. Essence

```mermaid
gantt
    title Divided runnables on core 1, first 20 ms (durations illustrative)
    dateFormat x
    axisFormat %L
    section 1 ms task
    runs every 1 ms             :a1, 0, 20
    section divide by 10 in 1 ms task
    data adapter Rx and Tx      :b1, 0, 1
    data adapter Rx and Tx      :b2, 10, 11
    section 5 ms task
    activation                  :c1, 0, 2
    activation                  :c2, 5, 7
    activation                  :c3, 10, 12
    activation                  :c4, 15, 17
    section divide by 2 in 5 ms task
    crypto request and result   :d1, 1, 2
    crypto request and result   :d2, 11, 12
```
*A divider lets a slower runnable ride in a faster task: it runs on the first activation and then on every N-th one.*

AUTOSAR lets the RTE run a runnable with a `TimingEvent` of period P inside a task
whose period is T, as long as P is an integer multiple of T. The RTE generator learns
T from `OsTaskPeriod` (SWS_OS 10.2.31) and must reject a period that is not a
multiple (SWS_RTE 4.2.2.8). It then emits a counter in the task body: the runnable
runs when the counter is zero; at the end of the task the counter is decremented or
reloaded with N−1. An optional *activation offset* shifts the phase of runnables within
the task to smooth the load (SWS_RTE 4.2.3.2).

#### 2. In the Reference Package

##### The six RTE dividers
`Rte.c` defines six `uint8` counters, all initialised to 0:

| Counter | Task (period) | Divider | Runnable period | Divided runnables |
|---------|---------------|---------|-----------------|-------------------|
| `…_NeoTask_C1_Q1_1ms_divby10_0` | 1 ms | 10 | 10 ms | data adapter Rx and Tx of a global library |
| `…_NeoTask_C1_Q1_5ms_divby2_0` | 5 ms | 2 | 10 ms | hardware security module request and result |
| `…_NeoTask_C2_Q1_10ms_divby10_0` | 10 ms | 10 | 100 ms | coolant-heater plausibility check and its adapter |
| `…_NeoTask_C2_Q1_10ms_divby100_0` | 10 ms | 100 | 1 s | field-data protocol main function |
| `…_NeoTask_C5_Q1_5ms_divby20_0` | 5 ms | 20 | 100 ms | main function of a device component |
| `…_NeoTask_C5_Q1_Infra_10ms_divby10_0` | 10 ms | 10 | 100 ms | field-data configuration time-out check and data handling |

Only a handful of runnables use dividers; nearly everything else sits in a task of its
own period. The periods come from the export values of the scheduling extension
(note 09), which is why `OsTaskPeriod` exists for raster tasks but not for background
or engine-synchronous tasks.

##### How the generated code works
In `NeoTask_C1_Q1_1ms.c` the divided calls are wrapped in an `if` on the counter being
zero. The data adapter's receive runnable sits early in the body, its transmit runnable
near the end, both under the same counter, so they run in the same activation. When
the transmit runnable runs it also sets a flag in a write-back bit array, so the implicit
buffer flush copies its outputs only in that activation. The very last RTE step of the
body updates the counter: if it is not zero it is decremented, else it is reloaded with
9. No activation offsets are configured: all six counters in `Rte.c` start at 0, so
every divided runnable runs in the first activation after start-up.

> [!WARNING]
> A divider counts *activations*, not time. If a 1 ms activation is lost (the task is
> still running when the next expiry point fires and the activation limit is 1), the
> 10 ms runnable silently stretches to 11 ms.

##### Two other counters that are *not* dividers
**Long-period counters** of the shell (note 07) are also dividers, but at task level:
they activate whole tasks of 20 ms to 1 s from a 10 ms task.

**Raster counters** of the scheduling extension look similar but only count. For each
task and most ISRs, `_neoout/neo_OsArSchedExtn_RasterCnt_Cfg.c` defines a `uint16`
counter and a `…_Cntr<task or ISR>_Proc` that increments it; the task versions also
call the response-time monitor of the measurement module (note 14). The extension adds this process to every
task end hook itself (auto assembly). The counters tell measurement tools and
monitoring functions that a raster is alive and how often it ran; they never gate a
call.

```mermaid
flowchart LR
    D["RTE divider: uint8, counts down, gates runnables"]
    L["shell long-period counter: activates slow tasks"]
    R["raster counter: uint16, counts up, feeds monitoring"]
    D --- L
    L --- R
    classDef rte fill:#ffe4b3,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class D rte
    class L,R svc
```
*Three counters with similar names but different jobs: dividing runnables, activating tasks, and counting runs.*

#### 3. Worked Example
Activation number k of `NeoTask_C2_Q1_10ms` starts at time 10·k ms. With the divide-by-100
counter starting at 0, the field-data main function runs at k = 0, 100, 200 …, i.e. at
0 s, 1 s, 2 s. Between runs the counter goes 99, 98, … 1, 0. If the core is overloaded
and three activations are lost in the first second, the second run happens at
1.03 s instead of 1 s.

#### 4. Elsewhere
| Approach | Pros | Cons |
|----------|------|------|
| Divider in faster task (here) | few tasks, shared data snapshot | runs at higher priority than needed; drifts on lost activations |
| Own task per period | clean priorities | more tasks, more stacks, more context switches |
| Activation offsets | smooth load in one task | needs WCET below the GCD of periods and offsets |

**Related**
- [07 Processes and rasters](07_processes_and_rasters.md) · [10 Generated task bodies](10_generated_task_bodies.md) · [14 Runtime and stack measurement](14_runtime_and_stack_measurement.md)
- General: [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md) · [AUTOSAR timing and multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
