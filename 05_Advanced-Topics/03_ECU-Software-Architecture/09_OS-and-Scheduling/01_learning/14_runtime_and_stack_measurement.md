---
id: ecu-os-and-scheduling-n-14-runtime-and-stack-measurement
title: "Runtime and stack measurement"
kind: concept
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.5, 7.7.2, 7.12" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt/neo_OsMeasmt.c", symbols: [Os_Cbk_TaskStart, Os_Cbk_TaskEnd, Os_Cbk_ISRStart] }
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt/neo_OsMeasmt_TaskRespTime.c", symbols: [neo_OsMeasmt_TaskRespTime_Mon] }
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt/neo_OsMeasmt_CoreLoad.c", symbols: [neo_OsMeasmt_GetCoreLoadInfo_Proc] }
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt/neo_OsMeasmt_MultiStackTrace.c" }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_MultiStackTrace/neo_MultiStackTrace_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: Runtime and stack measurement

### Cue Column
- Which OS mechanisms for timing and stack protection are switched on, and which off?
- How is a task's response time measured, and where is the maximum kept?
- Where does the core load figure come from?
- How are stacks watched when OS stack monitoring is off?
- What do the OS trace callbacks feed?
- Which values survive a power cycle?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    K["RTA-OS kernel"] -->|"Os_Cbk_TaskStart/End, ISRStart/End"| CB["trace callbacks"]
    CB --> T1["timing tracer: trace buffer, core load"]
    RC["raster counter process at task end"] --> RT["response-time monitor"]
    K -->|"activation time, stopwatch"| RT
    RT --> NV["NvM: lifetime maxima"]
    T1 --> CL["core-load monitor"]
    CL --> NV
    CL -.->|"switched off in this build"| DEM["Dem event: core-load threshold"]
    ST["stack fill check per core"] --> DEM2["Dem event: stack threshold"]
    classDef os fill:#e0e0e0,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class K,CB os
    class T1,RC,RT,CL,ST,NV,DEM,DEM2 svc
```
*Three measurements built around the kernel: response time per task, load per core, stack use per core — each with a stored maximum; stack use also has an active diagnostic threshold.*

AUTOSAR OS offers *protection*: stack monitoring that detects overflow at a context
switch (SWS_OS 7.5) and timing protection with execution budgets and arrival-rate
limits (SWS_OS 7.7.2, scalability classes 2 and 4). It also defines hooks around the
kernel (SWS_OS 7.12). A production ECU usually wants *measurement* as well: how close
each task gets to its deadline, how loaded each core is, and how full each stack gets.

#### 2. In the Reference Package

##### What the OS does not do
The configuration is scalability class 3, so there is no OS timing protection, and
`OsStackMonitoring` is false. Kernel options for metering execution time and emitting
stack usage are on, so the kernel keeps the data that the measurement module reads
(note 02). Protection against overrun is therefore a *monitoring* job, not a kernel
reaction.

##### Response time per task
At the end of each task, the raster-counter process (note 11) calls
`neo_OsMeasmt_TaskRespTime_Mon`. It asks the kernel for the task's activation time,
subtracts it from the current stopwatch (`Os_Cbk_GetStopwatch`, note 06) and gets the
response time — activation to completion, including preemption. It keeps three values:

| Value | Meaning | Reset |
|-------|---------|-------|
| current | this activation | every run |
| cycle maximum | largest since last reset | calibration flag or trigger |
| lifetime maximum | largest ever, stored in an NvM block, survives power cycles | the same reset sets it to the current value |

The measurement report in `_neoout/neo_OsMeasmt_report.txt` lists 96 tasks (priority,
activation limit, core) and 55 ISRs (priority, category, core); the generated
configuration counts the same 96 tasks and 55 ISRs.

##### Load per core
`neo_OsMeasmt_GetCoreLoadInfo_Proc` converts a load figure per core (fraction of 64k)
into a percentage and keeps current, cycle maximum and lifetime maximum, again with an
NvM table. The code can report a Dem event (`…_CoreLoadThreshold`) when a core passes
a calibratable threshold, but this build switches that check off
(`NEO_OSMEASMT_CORELOAD_DEM` is `STD_OFF` in `_neoout/neo_OsMeasmt_Cfg.h`). The load figure
comes from the timing tracer (GLIWA T1): the same file enables the tracer-based core
load and the software trace.

##### Trace callbacks
`neo_OsMeasmt.c` implements the kernel callbacks `Os_Cbk_TaskActivated`,
`Os_Cbk_TaskStart`, `Os_Cbk_TaskEnd`, `Os_Cbk_ISRStart`, `Os_Cbk_ISREnd` and the cross-core
ISR start/end pair. With the tracer on they write start, stop and activation events
into the tracer's buffer with interrupts briefly locked; with it off they compile to
nothing. `Os_Cbk_TaskStart` also pushes the task context for the scheduling extension
when mixed-mode scheduling needs it.

> [!NOTE]
> Response time is measured by the task itself at its end, from the kernel's
> activation stamp. A task that never ends — or whose activation was lost — produces
> no sample, so pair this with the raster counters to see missing runs.

##### Stacks
`neo_OsMeasmt_MultiStackTrace.c` checks stacks per core without OS support. Its
configuration (`NeoConf/NeoOs/neo_MultiStackTrace/neo_MultiStackTrace_Cfg.h`) enables it,
and for this device family it watches one stack per core, six in all (the 12-stack
branch, with a second context-save stack per core, is for another controller family).
It does not pre-fill the stacks with a pattern and defines eight limit positions per
stack, marked with fixed "key" words: two at the stack's overflow and underflow
boundaries and six at 95, 90, 85, 80, 75 and 70 % of the stack (`_neoout/neo_OsMeasmt_Cfg.h`,
`_neoout/neo_OsMeasmt_MultiStackTrace_Cfg.h`). A periodic process per core checks which
markers have been overwritten and keeps current and lifetime maxima; a handler on core
0 reports a Dem event (`…_Threshold`) when a limit is crossed. No package source outside
the kernel calls the kernel's own stack-usage APIs (`GetTaskMaxStackUsage` and
similar).

```mermaid
flowchart TB
    S100["stack top: 100 %"] --> M95["marker 95 %"]
    M95 --> M90["marker 90 %"]
    M90 --> M80["markers 85, 80, 75 %"]
    M80 --> M70["marker 70 %"]
    M70 --> SB["stack base"]
    classDef svc fill:#e6d9ff,stroke:#333
    class S100,M95,M90,M80,M70,SB svc
```
*Watermarks instead of a guard: the deepest overwritten marker shows the worst stack use so far.*

#### 3. Worked Example
`NeoTask_C1_Q1_2ms` is activated at t = 4.000 ms and ends at 4.380 ms after being
preempted once by the 1 ms task. Its end hook calls the raster counter, which
increments the run count and calls the monitor: current = 380 µs. If the cycle maximum
was 350 µs it becomes 380 µs; if the lifetime maximum read from NvM was 420 µs, it
stays. The 2 ms deadline leaves 1.62 ms margin.

#### 4. Elsewhere
| Need | Reference package | AUTOSAR OS protection | Typical RTOS |
|------|-------------------|-----------------------|--------------|
| Overrun | monitored response time, Dem | execution budget, protection hook | watchdog per task |
| Load | tracer-based core load | — | idle-task counter |
| Stack | watermark markers, Dem | overflow check at switch | canary + high-water mark |

**Related**
- [11 Rate division inside a task](11_rate_division_inside_a_task.md) · [06 Target port layer](06_target_port_layer.md) · [15 Reading the schedule report](15_reading_the_schedule_report.md)
- General: [RTA-OS](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/README.md) · [AUTOSAR timing and multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
