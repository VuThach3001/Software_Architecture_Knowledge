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
    - { package: Rte, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c", symbols: [Rte_RECount] }
    - { package: Rte, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
    - { package: NeoOs, path: "_neoout/neo_OsArSchedExtn_RasterCnt_Cfg.c" }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c", symbols: [neo_OsShell_ActivateLongPeriodTasks] }
status: reviewed
---

# Cornell Notes

## Topic: Rate division inside a task

### Cue Column
- How can a 10 ms runnable live in a 1 ms task?
- What does the RTE generator need to know to build a divider?
- What do the `Rte_RECount_<task>_divbyN_k` variables look like and when do they change?
- How do you read the task, the divider and the runnable period from the name of such a counter?
- How do the scheduling extension's raster counters differ from rate dividers?
- What happens to divided runnables if the task skips an activation?

### Notes Section

#### 1. Essence

```mermaid
gantt
    title Invented example: divided runnables on core X, first 20 ms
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
    service component           :d1, 1, 2
    service component           :d2, 11, 12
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

##### The RTE dividers
`Rte.c` defines one `uint8` counter per task and divider. The invented training project of
[note 02](02_os_configuration_values.md) has three:

| Counter | Task (period) | Divider | Runnable period | Divided runnables |
|---------|---------------|---------|-----------------|-------------------|
| `…_NeoTask_CX_Q1_1ms_divby10_0` | 1 ms | 10 | 10 ms | data adapter Rx and Tx of a library |
| `…_NeoTask_CX_Q1_5ms_divby2_0` | 5 ms | 2 | 10 ms | two runnables of a service component |
| `…_NeoTask_CZ_Q1_10ms_divby10_0` | 10 ms | 10 | 100 ms | main function of a slow service |

Usually only a few runnables use dividers; nearly everything else sits in a task of its
own period. The periods come from the export values of the scheduling extension
(note 09), which is why `OsTaskPeriod` exists for raster tasks but not for background
or engine-synchronous tasks.

##### How the generated code works
In a task body such as `NeoTask_CX_Q1_1ms.c` the divided calls are wrapped in an `if` on the counter being
zero. In the example the data adapter's receive runnable sits early in the body, its transmit runnable
near the end, both under the same counter, so they run in the same activation. When
the transmit runnable runs it also sets a flag in a write-back bit array, so the implicit
buffer flush copies its outputs only in that activation. The very last RTE step of the
body updates the counter: if it is not zero it is decremented, else it is reloaded with
9. Without an activation offset a counter starts at 0, so
the divided runnable runs in the first activation after start-up.

> [!WARNING]
> A divider counts *activations*, not time. If a 1 ms activation is lost (the task is
> still running when the next expiry point fires and the activation limit is 1), the
> 10 ms runnable silently stretches to 11 ms.

##### Two other counters that are *not* dividers
**Long-period counters** of the shell (note 07) are also dividers, but at task level:
they activate whole tasks of 20 ms to 1 s from one fast periodic task.

**Raster counters** of the scheduling extension look similar but only count. For each
task and most ISRs, `_neoout/neo_OsArSchedExtn_RasterCnt_Cfg.c` defines a `uint16`
counter and a `…_Cntr<task or ISR>_Proc` that increments it; the task versions also
call the response-time monitor of the measurement module (note 14). The extension adds this process to every
task end hook itself (auto assembly). The counters show measurement tools how
often a task ran; they never gate a call.

```mermaid
flowchart LR
    D["RTE divider: uint8, counts down, gates runnables"]
    L["shell long-period counter: activates slow tasks"]
    R["raster counter: uint16, counts up, one step per run"]
    D --- L
    L --- R
    classDef rte fill:#ffe4b3,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class D rte
    class L,R svc
```
*Three counters with similar names but different jobs: dividing runnables, activating tasks, and counting runs.*

#### 3. Worked Example
Activation number k of `NeoTask_CZ_Q1_10ms` starts at time 10·k ms. With the divide-by-10
counter starting at 0, the divided main function runs at k = 0, 10, 20 …, i.e. at
0 ms, 100 ms, 200 ms. Between runs the counter goes 9, 8, … 1, 0. If the core is overloaded
and three activations are lost in the first 100 ms, the second run happens at
130 ms instead of 100 ms.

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
