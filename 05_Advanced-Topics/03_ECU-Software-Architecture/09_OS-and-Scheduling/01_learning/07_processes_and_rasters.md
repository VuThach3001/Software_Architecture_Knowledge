---
id: ecu-os-and-scheduling-n-07-processes-and-rasters
title: "Processes and rasters: how periodic work is laid out"
kind: concept
packages: [NeoOs, NeoConf, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.1, 7.3, 10.2.23, 10.2.26" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.6, 4.2.2.8" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [NeoTable_Drv, OsScheduleTableExpiryPoint] }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c", symbols: [neo_OsShell_ActivateLongPeriodTasks] }
status: reviewed
---

# Cornell Notes

## Topic: Processes and rasters: how periodic work is laid out

### Cue Column
- What is a "process", and how does it differ from an AUTOSAR runnable?
- What is a raster, and which rasters exist?
- Which rasters come from the schedule table, and which from a counter in a 10 ms task?
- Why are expiry points spread over 0, 1, 2, 2.5, 3 … 9 ms instead of all at 0?
- In which order do the processes of one raster run?
- Why is a 100 ms task on core 5 started by a process of a core-0 task?

### Notes Section

#### 1. Essence

![Animated timeline of core 1 over one 10 ms cycle: raster tasks start at expiry points and run their processes in order, by priority](assets/07_processes_and_rasters-raster-timeline.svg)
*Core 1 over one 10 ms cycle. Each box is a raster task; its stripes are processes in schedule order. The cursor steps one millisecond at a time and highlights what starts there.*

The reference package splits periodic work into small C functions with no arguments
and no return value, called **processes**. A process does not decide when it runs:
the schedule specification lists it inside a task, and the task is activated with a
fixed period — its **raster**. Because many processes share one task, the OS needs only
97 tasks for about 5,000 distinct processes.

```mermaid
flowchart LR
    ST["NeoTable_Drv: 10 ms, 12 expiry points"] -->|"ActivateTask"| R1["1, 2, 2.5, 5, 10 ms tasks"]
    R1 -->|"10 ms task runs a counter"| LP["neo_OsShell_ActivateLongPeriodTasks"]
    LP -->|"ActivateTask"| R2["20, 50, 100, 200, 1000 ms tasks on core 0"]
    R2 -->|"process at the end"| R3["20, 100, 1000 ms tasks on core 5"]
    R1 --> P["processes in schedule order"]
    R2 --> P
    R3 --> P
    classDef os fill:#e0e0e0,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    classDef app fill:#cfe8ff,stroke:#333
    class ST,R1,R2,R3 os
    class LP svc
    class P app
```
*Three levels of activation: the schedule table starts fast rasters, a counter in a 10 ms task starts slow rasters, and some slow tasks start their twin on another core.*

AUTOSAR offers the same building blocks under different names: a runnable entity
triggered by a `TimingEvent`, mapped to a task (SWS_RTE 4.2.2.6, 4.2.2.8), and a
schedule table whose expiry points activate tasks (SWS_OS 7.3). The reference package
uses both worlds side by side; note 10 shows how they meet in one task body.

#### 2. In the Reference Package

##### The schedule table carries rasters up to 10 ms
`NeoTable_Drv` lasts 10 ms (10,000,000 ticks of the 1 ns `SystemTimer`), repeats,
and has twelve expiry points. Every millisecond point activates the 1 ms tasks; even
points add the 2 ms tasks; 0, 2.5, 5 and 7.5 ms carry the 2.5 ms task; 0 and 5 ms
carry the 5 ms tasks; and the 10 ms tasks are **spread** across the cycle:

| Offset | Extra 10 ms work started here (besides faster rasters) |
|--------|---------------------------------------------------------|
| 0 ms | application 10 ms on cores 2 and 5; monitoring 10 ms on core 2; safety 10 ms on core 0 |
| 2 ms | infrastructure 10 ms on core 1 |
| 3 ms | infrastructure 10 ms on cores 0 and 3 |
| 5 ms | safety 10 ms on core 2; infrastructure 10 ms on core 2 |
| 7 ms | safety 10 ms on cores 1 and 3; infrastructure 10 ms on cores 4 and 5 |
| 9 ms | safety 10 ms on cores 4 and 5 |

Spreading keeps the peak load low and puts the infrastructure work (communication,
diagnostics) in slots where the fast rasters have finished. In total the table makes
58 activations per cycle. Two smaller tables exist: `NeoTable_CalWup` (five points,
six activations, calibration wake-up) and `NeoTable_Shutdown` (one point, one
activation); all three together make 65.

##### Slow rasters come from a counter
Rasters of 20 ms and above are not in any table. Near the end of `NeoTask_C2_Q1_10ms`'s
list an event calls `neo_OsShell_ActivateLongPeriodTasks`. It keeps one down-counter per
raster (reload values 2, 5, 10, 20 and 100 for 20, 50, 100, 200 and 1000 ms) and
activates the core-0 tasks when a counter reaches zero (`NeoTask_C0_Q1_20ms`,
`NeoTask_C0_Q1_50ms`, `NeoTask_C0_C1_100ms` and `NeoTask_C0_Q1_100ms`, `NeoTask_C0_Q1_200ms`,
`NeoTask_C0_Q1_1000ms`). A 40 ms branch exists in the code but is compiled only when a
40 ms task is configured, which it is not. Start values (1, 1, 2, 4, 8) are chosen so
the slow tasks **do not all fall into the same 10 ms slot**: a comment counts, per
second, 24 slots with no slow task, 66 with one, and 10 with two. Processes in the end
hooks of `NeoTask_C0_Q1_20ms`, `NeoTask_C0_Q1_100ms` and `NeoTask_C0_Q1_1000ms`
(`SwadpActivate_5Q1_<raster>_Task_Proc`) then activate the core-5 twins.

> [!NOTE]
> A slow raster's period is only as good as its trigger. If `NeoTask_C2_Q1_10ms`
> overruns, every raster from 20 ms to 1 s slips with it.

##### Processes inside a task
The schedule specification (note 08) lists, per task, an ordered sequence of
processes and RTE events. Examples:

| Task | Processes | RTE events |
|------|-----------|------------|
| `NeoTask_C1_Q1_1ms` | 93 | 7 |
| `NeoTask_C1_Q1_2ms` | 29 | 3 |
| `NeoTask_C2_Q1_10ms` | 824 | 57 |
| `NeoTask_C0_Q1_100ms` | 713 | 6 |

Order is meaningful: a process that computes a value runs before the process that
uses it in the same raster. Groups mark ranges that belong together, for example
code-sharing sections and fixed end sequences that must stay last. The 1 ms task on
core 1 mixes air-path and after-treatment actuator processes (throttle, exhaust-gas
recirculation, turbocharger, urea dosing) with library processes that move data.

##### Rasters inside a raster
Some work runs slower than its task. The RTE generator adds counters such as
"divide by 10" inside the 1 ms task, so a runnable runs every 10th activation. The
scheduling extension's raster counters, despite the similar name, only count how
often each task ran. Note 11 compares both.

#### 3. Worked Example
At 5 ms on core 1: the expiry point activates `NeoTask_C1_Q1_1ms` (13),
`NeoTask_C1_Q1_2x5ms` (10) and `NeoTask_C1_Q1_5ms` (9). The 1 ms task runs its 93
processes first. Then the 2.5 ms task runs, then the 5 ms task. If the 1 ms task of
6 ms arrives while the 5 ms task is still running, the 5 ms task is preempted and
resumes afterwards. The background task runs whenever nothing else is ready.

#### 4. Elsewhere
| Concept | Reference package | Plain AUTOSAR | Small RTOS |
|---------|-------------------|---------------|------------|
| Unit of work | process (`void f(void)`) | runnable entity | function call in a task loop |
| Period source | schedule table + counters | `TimingEvent` with period | `vTaskDelayUntil` per task |
| Order in a task | schedule specification | RTE generator, by mapping position | code order |

**Related**
- [08 Schedule specification file](08_schedule_specification_file.md) · [10 Generated task bodies](10_generated_task_bodies.md) · [11 Rate division inside a task](11_rate_division_inside_a_task.md)
- [RTE and legacy processes](../../10_RTE-and-Legacy-Processes/README.md)
- General: [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
