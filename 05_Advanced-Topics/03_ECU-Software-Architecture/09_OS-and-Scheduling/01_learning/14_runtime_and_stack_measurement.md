---
id: ecu-os-and-scheduling-n-14-runtime-and-stack-measurement
title: "Runtime and stack measurement"
kind: concept
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.5, 7.7.2" }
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
- What is the difference between protection by the OS and measurement by a module?
- How is a task's response time measured, and where is the maximum kept?
- Where does the core load figure come from?
- How does a watermark show the deepest use of a stack?
- What do the OS trace callbacks feed?
- Which values survive a power cycle?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    K["RTA-OS kernel"] -->|"Os_Cbk_TaskStart/End, ISRStart/End"| CB["trace callbacks"]
    CB --> T1["timing tracer: trace buffer, own load figure"]
    RC["raster counter process at task end"] --> RT["response-time monitor"]
    K -->|"activation time, stopwatch"| RT
    RT --> NV["NvM: lifetime maxima"]
    K -->|"idle time per core"| CL["core-load monitor"]
    CL --> NV
    ST["stack fill check per core"] --> MX["stack maxima"]
    classDef os fill:#e0e0e0,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class K,CB os
    class T1,RC,RT,CL,ST,NV,MX svc
```
*Three measurements built around the kernel: response time per task, load per core, stack use per core. Each keeps a current value and a maximum.*

AUTOSAR OS offers *protection*. Stack monitoring looks for an overflow at a context switch
(SWS_OS 7.5). Timing protection limits three things: the execution time of a task, the time
it holds a lock, and how often it is activated (SWS_OS 7.7.2). Protection needs a limit and
a reaction. *Measurement* needs neither. It only records how close each task gets to its
deadline, how loaded each core is and how full each stack gets.

| | Protection | Measurement |
|---|---|---|
| Question | Is the limit broken now? | How large was the value so far? |
| Who does it | the kernel | a module beside the kernel |
| Result | an error and a reaction | current value and maximum |
| Main use | keep a fault from spreading | integration, tests, planning of reserves |

A project configures which of the two it uses for which resource.

#### 2. In the Reference Package

##### The measurement module
`NeoOs/neo_OsMeasmt` measures beside the kernel. The kernel helps in two ways. It stores
the activation time of each task, and it calls trace callbacks at each start and end of a
task or ISR. Vendor options in the OS configuration switch on the metering of execution time
(note 02).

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

The measurement report in `_neoout/neo_OsMeasmt_report.txt` lists the tasks (priority,
activation limit, core) and ISRs (priority, category, core) that the module knows.

##### Load per core
`neo_OsMeasmt_GetCoreLoadInfo_Proc` converts a load figure per core (fraction of 64k)
into a percentage and keeps current, cycle maximum and lifetime maximum, again with an
NvM table. The load figure comes from the kernel. The module reads how long each core was
idle since the last run, divides this by the elapsed time and counts the rest as load. The
timing tracer (GLIWA T1) can deliver a second figure of its own. The generated header
`_neoout/neo_OsMeasmt_Cfg.h` holds the switches that connect the module to the tracer.

##### Trace callbacks
`neo_OsMeasmt.c` implements the kernel callbacks `Os_Cbk_TaskActivated`,
`Os_Cbk_TaskStart`, `Os_Cbk_TaskEnd`, `Os_Cbk_ISRStart`, `Os_Cbk_ISREnd` and the cross-core
ISR start/end pair. With the tracer on they write start, stop and activation events
into the tracer's buffer with interrupts briefly locked; with it off they compile to
nothing. `Os_Cbk_TaskStart` also pushes the task context for the scheduling extension
when mixed-mode scheduling needs it.

> [!NOTE]
> A measured maximum is the largest value *so far*. It is not the worst case: a rare
> combination of interrupts may still produce a larger one. For a guarantee, timing
> analysis calculates the worst case from execution times and priorities.

##### Stacks
`neo_OsMeasmt_MultiStackTrace.c` measures the stack use of the cores. The project part is in
`NeoConf/NeoOs/neo_MultiStackTrace/neo_MultiStackTrace_Cfg.h`, the generated part in
`_neoout/neo_OsMeasmt_MultiStackTrace_Cfg.h`. The module uses **watermarks**. This is a
common technique:

1. A known word, the marker, is written to fixed positions of the stack.
2. The program runs. A growing stack overwrites the markers that it reaches.
3. A periodic process compares the markers with the known word. The deepest marker that has
   changed shows how far the stack has grown.

```mermaid
flowchart TB
    S100["end of the stack: 100 % used"] --> M75["marker at 75 %: intact"]
    M75 --> M50["marker at 50 %: overwritten"]
    M50 --> M25["marker at 25 %: overwritten"]
    M25 --> SB["stack base: 0 % used"]
    classDef ok fill:#d9f2d9,stroke:#333
    classDef used fill:#ffe4b3,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class M75 ok
    class M50,M25 used
    class S100,SB svc
```
*Invented levels: the stack has used more than 50 % at some time, but it has not reached the marker at 75 %.*

More markers give a finer result but cost more run time for the check. The number of markers,
their positions and what follows from a high value are project settings.

#### 3. Worked Example
All times in this example are invented. `NeoTask_C1_Q1_2ms` is activated at t = 4.000 ms and
ends at 4.380 ms after being preempted once by the 1 ms task. Its end hook calls the raster counter, which
increments the run count and calls the monitor: current = 380 µs. If the cycle maximum
was 350 µs it becomes 380 µs; if the lifetime maximum read from NvM was 420 µs, it
stays. The next activation comes 2 ms after the first one, so 1.62 ms were left.

Now the stack, also with invented numbers. A stack of 4,096 bytes has markers at 25, 50 and
75 %. The markers at 25 % and 50 % are overwritten, the one at 75 % is intact. So the stack
has used between 0.50 × 4,096 = 2,048 and 0.75 × 4,096 = 3,072 bytes.

#### 4. Elsewhere
| Need | Reference package | AUTOSAR OS protection | Typical RTOS |
|------|-------------------|-----------------------|--------------|
| Run time | measured response time | execution budget (SC2, SC4) | trace tool or run-time statistics |
| Load | core load from idle time | — | idle-task counter |
| Stack | watermarks | overflow check at a context switch | canary and high-water mark |

**Related**
- [11 Rate division inside a task](11_rate_division_inside_a_task.md) · [06 Target port layer](06_target_port_layer.md) · [15 Reading the schedule report](15_reading_the_schedule_report.md)
- General: [RTA-OS](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/README.md) · [AUTOSAR timing and multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
