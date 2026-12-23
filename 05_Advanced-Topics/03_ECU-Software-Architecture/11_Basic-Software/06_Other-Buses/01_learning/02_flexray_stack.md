---
id: ecu-bsw-other-buses-n-02-flexray-stack
title: FlexRay stack
kind: flow
packages: [NeoFrStack, NeoOs, NeoComVeh, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_FlexRayInterface, section: "7.6.4, 7.6.4.1, 7.6.4.2, 7.6.5, 8.5.1" }
  code:
    - { package: configuration_output, path: "_neoout/FrIf_Cfg.h" }
    - { package: configuration_output, path: "_neoout/FrIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/Fr_Cfg.h" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Isr_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neocomscl_coor_auto_fr.c" }
    - { package: NeoFrStack, path: "NeoFrStack/FrIf/FrIf.c" }
    - { package: NeoFrStack, path: "NeoFrStack/Fr/neo_Fr.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_FrSyncnJob1.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_FrSyncnJob3.c" }
status: draft
---

# Cornell Notes

## Topic: FlexRay stack

### Cue Column
- What starts the job list in the reference package?
- Why is there a task between the interrupt and the job list?
- What does each of the three tasks do around the job list?
- How does the job list find its place again after a loss?

### Notes Section

#### 1. Essence

![Four steps of one FlexRay job in the reference package: timer, interrupt, task, job list](assets/02_flexray_stack-timer-to-job-list.svg)
*One FlexRay job. The controller timer starts it, a task does the work, and the job list sets the timer again.*

FlexRay gives each frame a fixed place in a repeating cycle. Software must read and write the frame
buffers at matching times. FrIf does this with a **job list**: a list of jobs, each with a cycle
number, a time inside the cycle and a set of operations. An **absolute timer** of the FlexRay controller
fires when the next job is due. The general note [FlexRay stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/11_flexray_stack.md)
explains transmission modes, confirmations and update bits.

#### 2. In the Reference Package

##### What the configuration contains

The job structure is the one of the package: three jobs in each of the 64 cycles. The frame and buffer numbers are
**invented**:

| Item | Count |
|---|---|
| Jobs | 192, which is 3 in each of the 64 cycles |
| Frames known to the job list (invented) | 40: 10 sent, 30 received |
| Message buffers in the driver (invented) | 25 |
| Upper layers with callbacks | PduR, FrArTp, FrNm, Xcp |

There are fewer buffers than frames. This works with buffer multiplexing, an option of the driver. One buffer can then
serve several frames at different times.

##### From the timer to the task

```mermaid
sequenceDiagram
  participant T as Controller timer
  participant I as Interrupt on core 2
  participant K as FlexRay task on core 2
  participant F as FrIf job list
  T->>I: job time reached
  I->>I: count the interrupt in this cycle
  I->>K: ActivateTask for job 1, 2 or 3
  I->>I: driver acknowledges the timer
  K->>F: FrIf_JobListExec
  F->>T: set the time of the next job
  F->>F: receive, confirm, transmit
```
*No schedule table of the operating system takes part. The FlexRay controller itself is the clock.*

All FlexRay interrupts arrive in `NeoIsr_C2_Q1_Flxr0`. It first calls a hook in a generated coordinator
file, `neocomscl_coor_auto_fr.c`, and then the driver. The hook separates two cases:

- **Cycle start.** It sets the interrupt counter of the cycle to zero and reads the bus status.
- **Timer.** It adds one to the counter. The first, second and third timer interrupt of a cycle activate
  the tasks for job 1, job 2 and job 3.

The three tasks have the same priority on core 2. They stand one step above the 10 ms task and one step
below the 2 ms task of that core.

##### Standard and package compared

| Question | The standard says | This package does |
|---|---|---|
| Where does the job list run? | It is registered as the interrupt routine of the timer. A separate high-priority task is allowed | In three tasks. The call in the driver interrupt is switched off |
| How many functions? | One per cluster | One function, called from three tasks |
| When is the next timer set? | Before the operations run | The same |
| Late or lost? | Set a flag or resynchronise at once | Resynchronise at once, then report a runtime error |

The task keeps the interrupt short. It also lets other modules work directly before and after the job
list, at the right moment of the cycle.

##### What the three tasks do

| Task | Before the job list | After the job list |
|---|---|---|
| Job 1 | Nothing for the bus | Main functions of SecOC, IpduM and Com for reception, a few application processes, transport |
| Job 2 | Nothing | Transport |
| Job 3 | Network management adapters, ComM, then Com, IpduM and SecOC for transmission | FrNm, ComM channel, transport, FrSM, FrIf main function |

Received data goes from the buffer through Com to an application process **in the
same task run**. Job 3 shows the opposite direction. Com packs its signals just before the job
list collects the frames.

##### Inside the job list

`FrIf_JobListExec` works in a fixed order:

1. Read the global time and compare it with the time of the current job.
2. Set the timer for the next job and move the job counter.
3. Read the frames listed for the job that has just passed and indicate them.
4. Confirm the frames sent in that job.
5. Prepare the frames listed for the next job.

A callback can also be attached to a job. It is a good place for work that must run once per cycle, for example
the main function that sends Xcp data.

##### Finding the place again

The first synchronisation starts in the driver. At the first cycle start with a running bus it calls
`FrIf_SyncJob` once. The function reads the current cycle, adds two and searches the first job at or
after that cycle. The reserve of two cycles makes sure that the timer value lies in the future. The same
function helps when a job comes too late.

If the interrupts stop completely, no timer can start anything. For this case the tasks have a second
starter, which is part of [note 03](03_flexray_os_synchronisation.md).

#### 3. Worked Example

Which job runs, and which one comes next? Number the jobs from 0 to 191 and use the structure of three
jobs per cycle.

**Normal case.** The third timer interrupt arrives in cycle 20.

- Job number: $20 \times 3 + 2 = 62$.
- The hook activates the task for job 3.
- The job list sets the timer for job 63, the first job of cycle 21.
- It reads the frames listed for job 61, confirms the ones sent there and prepares those of job 63.

**After a loss.** The job list finds a wrong time and the controller reports cycle 62.

- Search cycle: $(62 + 2) \bmod 64 = 0$.
- The first job of cycle 0 has the number 0.
- The timer is set to that job. The job list does not run until then.

The list lost the rest of cycle 62 and all of cycle 63. On the bus the frames of the other nodes went on
in that time. The software only had no access to them. If the gap is longer than its time-out, the second starter
of note 03 runs the tasks in between, without the job list.

**A check for a trace.** Count the runs of `FrIf_JobListExec` per task in 64 cycles. A healthy bus gives
64 in each task. If job 3 has fewer than job 1, look first for late jobs. If all three are missing
together, look at the bus. Do not count the task activations: the second starter also activates the
tasks when the bus is silent.

#### 4. Elsewhere

A simpler project calls the job list directly in the interrupt, as the standard describes it. That is
fine for a few frames. With many frames the interrupt becomes long and delays everything of lower
priority on that core.

Time-triggered Ethernet solves the same problem in another way. The switch and the network card keep
the send times in hardware, and software only fills queues. There is no job list, but the planning work
moves into the network configuration.

**Related**
- [03 · FlexRay–OS synchronisation](03_flexray_os_synchronisation.md)
- [FlexRay stack in general](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/11_flexray_stack.md)
- [Package page: NeoFrStack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
