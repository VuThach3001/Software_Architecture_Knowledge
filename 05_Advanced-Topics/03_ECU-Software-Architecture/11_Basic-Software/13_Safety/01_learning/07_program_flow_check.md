---
id: ecu-bsw-safety-n-07-program-flow-check
title: Program-flow check
kind: concept
packages: [NeoSftyHw, NeoMo, NeoPartnMgr]
sources:
  spec:
    - { release: R19-11, document: EXP_FunctionalSafetyMeasures, section: "2.3" }
    - { release: R19-11, document: SWS_WatchdogManager, section: "7.2.3" }
  code:
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ProgFlowChk/neof_NeoSftyHw_ProgFlowChk.c", symbols: [neof_NeoSftyHw_ProgFlowChk_Set, neof_NeoSftyHw_ProgFlowChk_Check] }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ProgFlowPartn" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ProgFlowCen" }
    - { package: NeoMo, path: "NeoMo/NeoMoExe_Co" }
    - { package: NeoPartnMgr, path: "NeoPartnMgr" }
status: reviewed
---

# Cornell Notes

## Topic: Program-flow check

### Cue Column
- Which three errors in a call sequence must be found?
- How can one number represent a whole call order?
- Why does a process mark its start *and* its end?
- What are the three stages of the check in the package?
- Where does the expected result come from?
- How is this different from logical supervision in the watchdog manager?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Process A<br/>mark"] --> B["Process B<br/>mark"]
  B --> C["Process C<br/>mark"]
  C --> S["One signature<br/>for this order"]
  X["Expected signature<br/>known from the build"] --> Q{"Equal?"}
  S --> Q
  Q -->|"yes"| Y["The order was right"]
  Q -->|"no"| N["Skipped, repeated<br/>or swapped"]
  classDef mon fill:#fff3b0,color:#3d3510
  classDef ctl fill:#d9f2d9,color:#193c2c
  class A,B,C mon
  class S,X,Q,Y,N ctl
```
*Each process leaves a mark. The marks are folded into one number that depends on the order.*

A monitor only helps if it really runs. A program-flow check proves this. It must find
three errors: a step is **skipped**, a step runs **twice**, two steps are **swapped**.

A counter is not enough. It finds a skipped step, but not two swapped ones. The usual
solution is a **signature**: each step mixes its own identifier into a running number.
The mixing must depend on the order.

AUTOSAR calls this logical supervision. It works with checkpoints and a graph of
allowed transitions (EXP_FunctionalSafetyMeasures 2.3, SWS_WatchdogManager 7.2.3).

| | Checkpoint graph | Signature |
|---|---|---|
| Checked | At each checkpoint | Once, at the end of the sequence |
| Expected data | A table of allowed transitions | One number per sequence |
| Branches | Several allowed ways are possible | Each allowed way needs its own number |
| Error message | "Wrong step after step 4" | "Something in this sequence was wrong" |

#### 2. In the Reference Package

##### Three stages
The check is built like a ladder. Each stage vouches for the stage below:

```mermaid
flowchart TB
  P["Monitoring processes<br/>mark start and end"] --> K["ProgFlowChk<br/>one signature per task"]
  K -->|"queue"| R["ProgFlowPartn<br/>compares the tasks of a partition"]
  G["Expected flow<br/>from the build"] --> R
  R --> Z["ProgFlowCen<br/>collects all partitions"]
  classDef mon fill:#fff3b0,color:#3d3510
  classDef ctl fill:#d9f2d9,color:#193c2c
  classDef cfg fill:#e6d9ff,color:#302448
  class P mon
  class K,R,Z ctl
  class G cfg
```
*Many process marks become one signature, many signatures one partition result, many partition results one statement for the controller.*

| Stage | Module (`neof_NeoSftyHw_…`) | Scope |
|---|---|---|
| 1 | `ProgFlowChk` | One task |
| 2 | `ProgFlowPartn` | One partition |
| 3 | `ProgFlowCen` | The controller |

A **partition** is here a separately built program on the controller, as explained in note 03.
Three stages keep each part small. The first one only collects, the second one compares,
and the third one sees the whole controller.

In general, such a check has a limit: software inside the controller cannot judge a
controller that stands still. That is why a safety concept adds a watchdog with its own
clock. How the package connects the two is left out here on purpose.

##### Stage 1: marks
Two functions are enough:
- `neof_NeoSftyHw_ProgFlowChk_Set` at the start of a process
- `neof_NeoSftyHw_ProgFlowChk_Check` at its end

The identifier of the process goes into the signature. Two marks show more than one: a
process that starts but never reaches its end leaves an incomplete signature.

The generated instance layer finds the signature variable of the running task. So the
same source code can serve many tasks. Older monitors call the same service
under its old name; note 03 explains this.

##### Between the stages: queues
The stages run in different tasks, and these can belong to different cores and
OS-applications. A task cannot simply write into the variables of another one. The stages
use the queue services of `NeoPartnMgr`. The end of a task puts its result into a queue. The
partition stage reads it later. The two sides do not wait for each other.

##### The expected flow comes from the build
One configuration says which process runs in which task and in which order. The build
derives two things from it:

1. The dispatcher functions that call the processes. The generator `NeoMo/NeoMoExe_Co`
   writes them.
2. The expected flow of each task, as constants for stage 2. The generator of the instance
   layer (note 03) writes them. It reuses the configuration model of `NeoMoExe_Co`.

```mermaid
flowchart LR
  E["Task and process<br/>configuration"] --> G["Generators"]
  G --> D["Dispatcher:<br/>the real order"]
  G --> X["Constants:<br/>the expected order"]
  D --> T["Run time<br/>signature"]
  T --> Q{"Compare"}
  X --> Q
  classDef cfg fill:#e6d9ff,color:#302448
  classDef ctl fill:#d9f2d9,color:#193c2c
  class E cfg
  class G,D,X,T,Q ctl
```
*Call order and expectation have the same source. They meet again at run time.*

For an integrator this has a practical meaning. Do not call a monitoring process by hand
from another place. The call would leave marks that the build does not know. Add the
process to the configuration and generate again.

> [!NOTE]
> The signature method, the constants, the timing between the stages and the reaction
> are safety details of the package. They are left out here on purpose.

#### 3. Worked Example
The heater task runs three processes: read inputs, compute the limit, compare. We build
a **toy signature**. The rule and all numbers are invented, and the rule is far too weak
for real use:

new = (old × 3 + identifier) mod 256, start value 1

| Process | Identifier |
|---|---|
| Read inputs | 5 |
| Compute limit | 9 |
| Compare | 2 |

1. **Correct order 5, 9, 2:** 1 × 3 + 5 = 8, then 8 × 3 + 9 = 33, then 33 × 3 + 2 = 101.
   The build stores 101 as the expected number.
2. **Swapped 9, 5, 2:** 1 × 3 + 9 = 12, then 12 × 3 + 5 = 41, then 41 × 3 + 2 = 125.
   125 is not 101. The swap is found.
3. **Skipped 5, 2:** 1 × 3 + 5 = 8, then 8 × 3 + 2 = 26. This is also found.

A simple sum would give 5 + 9 + 2 = 16 in both orders of case 2. It cannot see a swap.
The factor 3 makes the position count.

Case 2 is dangerous in practice. If the limit is computed **before** the inputs are read,
the comparison uses the demand of the last run. The heater monitor would still say
"plausible" most of the time. Only the flow check notices.

#### 4. Elsewhere

| Approach | Where it fits |
|---|---|
| Signature per task, compared later | Many short processes in a fixed order |
| Logical supervision of the watchdog manager | Software with branches, standard interface |
| Window watchdog alone | Shows that something runs in time, not what runs |
| Control-flow checks added by a compiler | Fine detail inside functions, higher run time |

**Related**
- [02 Function monitoring](02_function_monitoring.md), [04 Watchdog manager and interface](04_watchdog_manager_and_interface.md)
- [Processes and rasters](../../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)
- [Watchdog stack (general)](../../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md)
- Package page: [Infrastructure (NeoSftyHw, NeoPartnMgr)](../../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
