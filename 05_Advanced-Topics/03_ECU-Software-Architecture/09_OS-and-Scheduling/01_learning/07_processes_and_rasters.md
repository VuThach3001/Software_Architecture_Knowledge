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
- Which rasters come from the schedule table, and which from a counter in a periodic task?
- Why do the 10 ms tasks start at different offsets instead of all at 0 ms?
- In which order do the processes of one raster run?
- How does a slow raster reach a second core?

### Notes Section

#### 1. Essence

![Animated timeline of core X over one 10 ms cycle, with invented priorities and times: raster tasks start at expiry points and run their processes in order, by priority](assets/07_processes_and_rasters-raster-timeline.svg)
*Core X of an invented training project over one 10 ms cycle. Each box is a raster task; its stripes are processes in schedule order. The cursor steps one millisecond at a time and highlights what starts there.*

The reference package splits periodic work into small C functions with no arguments
and no return value, called **processes**. A process does not decide when it runs:
the schedule specification lists it inside a task, and the task is activated with a
fixed period — its **raster**. Because many processes share one task, the OS needs
far fewer tasks than there are processes.

```mermaid
flowchart LR
    ST["NeoTable_Drv: repeating table"] -->|"ActivateTask"| R1["fast raster tasks"]
    R1 -->|"one fast task runs a counter"| LP["neo_OsShell_ActivateLongPeriodTasks"]
    LP -->|"ActivateTask"| R2["slow raster tasks on one core"]
    R2 -->|"process at the end"| R3["slow tasks on another core"]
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
*Three levels of activation: the schedule table starts fast rasters, a counter in one of the fast tasks starts slow rasters, and some slow tasks start their twin on another core.*

AUTOSAR offers the same building blocks under different names: a runnable entity
triggered by a `TimingEvent`, mapped to a task (SWS_RTE 4.2.2.6, 4.2.2.8), and a
schedule table whose expiry points activate tasks (SWS_OS 7.3). The reference package
uses both worlds side by side; note 10 shows how they meet in one task body.

#### 2. In the Reference Package

##### The schedule table carries the fast rasters
`NeoTable_Drv` is a repeating table. The numbers from here on belong to the **invented** training project of
[note 02](02_os_configuration_values.md). Its table lasts 10 ms (10,000,000 ticks of the 1 ns `SystemTimer`) and
has ten expiry points, one per millisecond. Every point activates the 1 ms task; even
points add the 2 ms task; 0 and 5 ms carry the 5 ms task; and the 10 ms tasks are **spread** across the
cycle. A 2.5 ms task would need two more points, at 2.5 and 7.5 ms.

| Offset | 10 ms task |
|--------|------------|
| 0 ms | `NeoTask_CZ_Q1_10ms` |
| 2 ms | `NeoTask_CX_Q1_10ms` |
| 3 ms | `NeoTask_CY_Q1_10ms` |
| 7 ms | `NeoTask_CY_C1_10ms` |

Spreading keeps the peak load low and puts infrastructure work (communication,
diagnostics) in slots where the fast rasters have finished. In total the table makes
10 + 5 + 2 + 4 = 21 activations per cycle. Other operating modes have their own, smaller tables:
`NeoTable_CalWup` for calibration wake-up and `NeoTable_Shutdown` for the shutdown phase.

##### Slow rasters come from a counter
Rasters of 20 ms and above are not in any table. Near the end of one fast periodic task,
in the training project a 10 ms task, an event calls `neo_OsShell_ActivateLongPeriodTasks`. It keeps one down-counter per
raster. The reload value is the raster divided by the period of that task, so 2 for 20 ms and 100 for 1000 ms. When a counter
reaches zero, the function activates the tasks of this raster, for example
`NeoTask_CY_Q1_20ms` or `NeoTask_CY_Q1_1000ms`.

The start values decide in which 10 ms slot a raster begins. They are chosen so that
the slow tasks **do not all fall into the same slot**. With the invented start values 1, 2 and 4 for the 20, 100 and
1000 ms tasks, the 20 ms task runs in the slots 1, 3, 5 …, the 100 ms task in 2, 12, 22 … and the
1000 ms task in slot 4. In one second (100 slots) 50 + 10 + 1 = 61 slots have one slow task, 39 have none and
no slot has two. With the same start value for all three, every 100 ms slot would also be a 20 ms slot.

A slow raster can also be needed on a second core. Then a process in the end hook of the slow task activates its
twin there.

> [!NOTE]
> A slow raster's period is only as good as its trigger. If the 10 ms task with the counter
> overruns, every raster from 20 ms to 1 s slips with it.

##### Processes inside a task
The schedule specification (note 08) lists, per task, an ordered sequence of
processes and RTE events. Fast tasks have short lists and slow tasks long ones, as in the training project:

| Task | Processes | RTE events |
|------|-----------|------------|
| `NeoTask_CX_Q1_1ms` | 10 | 2 |
| `NeoTask_CX_Q1_2ms` | 8 | 1 |
| `NeoTask_CY_Q1_100ms` | 40 | 4 |
| `NeoTask_CZ_Q1_10ms` | 50 | 6 |

Order is meaningful: a process that computes a value runs before the process that
uses it in the same raster. Groups mark ranges that belong together, for example
code-sharing sections and fixed end sequences that must stay last. One task
can mix processes of many different functions with library processes that move data.

##### Rasters inside a raster
Some work runs slower than its task. The RTE generator adds counters such as
"divide by 10" inside the 1 ms task, so a runnable runs every 10th activation. The
scheduling extension's raster counters, despite the similar name, only count how
often each task ran. Note 11 compares both.

#### 3. Worked Example
At 5 ms on core X of the training project: the expiry point activates `NeoTask_CX_Q1_1ms` (priority 10)
and `NeoTask_CX_Q1_5ms` (7). The 2 ms task is not due at an odd millisecond. The 1 ms task runs its 10
processes first. Then the 5 ms task runs. If the 1 ms and 2 ms tasks of
6 ms arrive while the 5 ms task is still running, the 5 ms task is preempted and
resumes after both. The background task runs whenever nothing else is ready.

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
