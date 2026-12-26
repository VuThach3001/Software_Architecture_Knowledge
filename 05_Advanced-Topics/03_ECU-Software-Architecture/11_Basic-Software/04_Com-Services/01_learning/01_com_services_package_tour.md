---
id: ecu-bsw-com-services-n-01-com-services-package-tour
title: Com services package tour
kind: concept
packages: [NeoComServices, NeoComVeh, NeoComCo, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.3.5, 7.8" }
  code:
    - { package: NeoComServices, path: "Com/Com_RxIndication.c" }
    - { package: NeoComServices, path: "Com/Com_MainFunctionRx.c" }
    - { package: configuration_output, path: "_neoout/NeoComScl_NetMtrx_RxSignalCopy.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/neomsgcp/neomsgcp_copy.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: Com services package tour

### Cue Column
- Which package turns a Com signal into a value the application reads?
- How do you find out which signals take the RTE route and which take the vehicle layer?
- Where does one received value sit, step by step, until its reader sees it?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  APP["Application functions"]
  RTE["RTE"]
  VEH["Vehicle layer: NeoComVeh"]
  COM["Com"]
  LD["LdCom"]
  MUX["IpduM"]
  R["PduR"]
  BUS["CanIf, FrIf, LinIf, transport layers"]
  APP --- VEH
  APP --- RTE
  VEH --- COM
  RTE --- LD
  COM --- R
  LD --- R
  MUX --- R
  R --- BUS
  classDef app fill:#cfe8ff
  classDef rte fill:#ffe4b3
  classDef srv fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0
  classDef ecu fill:#d9f2d9,color:#193c2c
  class APP app
  class RTE rte
  class COM,LD,MUX,R srv
  class VEH cdd
  class BUS ecu
```
*In the standard picture the RTE sits between Com and the application. Here a vehicle layer does that job for almost every signal.*

A bus moves blocks of bytes called PDUs. Applications want single values, such as a speed. Com is the
module in between: it packs values into PDUs and unpacks them again. PduR decides which module gets
which PDU. The basics are in the general notes linked below.

This note shows how the reference package splits that work, and where one value stops on its way.

#### 2. In the Reference Package

##### Three packages, three jobs

| Package | What it holds | Files | C files |
|---|---|---|---|
| `NeoComServices` | The AUTOSAR modules: `Com`, `PduR`, `IpduM`, `LdCom`, `Nm`, `ComM` | 517 | 168 |
| `NeoComVeh` | The vehicle layer, plus the network database and two generators | 690 | 15 |
| `NeoComCo` | Network demand and network-management adapters | 51 | 3 |

*Files counted on disk, all subfolders included.*

The service modules are mostly fixed code. `Com` has 57 C files, `ComM` 34, `PduR` 32 and `Nm` 31.
`IpduM` has 10 and `LdCom` only 4. Their behaviour comes from tables in the folder `_neoout`.

`NeoComVeh` is the opposite: 690 files and only 15 of them C files. Most of what runs is written by its
generators, so you find it in `_neoout` and not in the package folder. Note 07 opens that layer.

`ComM` lives in this package too, but it belongs to the mode topic. See
[Mode Management](../../01_Mode-Management/README.md).

##### An example project for this topic

Real numbers of a network belong to its owner. So all eight notes use one small **invented** project:

| PDU | Bus | Direction | Timing | Signals | Special |
|---|---|---|---|---|---|
| `Demo_Speed` | FlexRay | receive | every 20 ms | 4 | – |
| `Demo_Level` | CAN | receive | every 10 ms | 6 | Com uses it, and it is routed to FlexRay |
| `Demo_Sensor` | CAN | receive | every 10 ms | 14 | multiplexed: 4 layouts of 3 signals, static part of 2 |
| `Demo_Text` | FlexRay | receive | from time to time | none | one block of 100 bytes, transport protocol |
| `Demo_Status` | FlexRay | send | every 50 ms | 5 | – |
| `Demo_Cmd` | CAN | send | when a value changes | 3 | minimum delay of 20 ms |

So the example has 4 + 6 + 14 = 24 receive signals and 5 + 3 = 8 send signals.

##### Who hands the signals to the application?

The AUTOSAR layered model puts the RTE on top of Com. Whether a project works like this is visible in the
generated code. Count the calls of two Com functions:

| Reader or writer | Call to count | Where to search | Calls in the invented project |
|---|---|---|---|
| RTE reads a signal | `Com_ReceiveSignal` | `Rte.c` | 2 |
| RTE sends a signal | `Com_SendSignal` | `Rte.c` | 1 |
| Vehicle layer reads | `Com_ReceiveSignal` | generated copy files | 19 |
| Vehicle layer writes | `Com_SendSignal` | generated send files | 6 |
| Other modules write | `Com_SendSignal` | for example `NeoComCo`, for network-management data | 1 |

*One signal id per call. In a search, count calls and not declarations.*

In the reference package the answer is: **both routes exist, and the vehicle layer carries nearly
everything.** LdCom uses the RTE route too, through callbacks (note 05).

The invented project has 24 receive signals and 19 + 2 = 21 read calls. **Three signals have no read
call.** This is a normal result and no error by itself. A network matrix describes a whole PDU, also the
signals that this ECU does not need. The result says something about calls, not about data: a module can
also take the bytes of a whole PDU in a Com callout, without reading any signal.

##### Which task runs what

The generated task bodies in the folder `rtegen` give the answer. There is one file per task. Search them for a main function
of Com or for a conversion process. The file name is the task name, and by the rule `NeoTask_<Core>_<Partition>_<Period>` it also
tells you the core and the period. For the example project the result could look like this. Tasks, periods and the cores A
and B are **invented**:

| Step | Task | Core |
|---|---|---|
| FlexRay reception, then Com receive | FlexRay task for reception | A |
| FlexRay send | FlexRay task for transmission | A |
| Com receive and send for CAN | Communication task, 4 ms | B |
| Conversion of received FlexRay PDUs | Communication task, 4 ms | B |
| Reader of `Demo_Speed` | Application task, 20 ms | A |

Com's work for one bus and the conversion for that bus are separate calls. They can sit on different
cores, as for FlexRay in this example.

#### 3. Worked Example

Follow one signal of the invented PDU `Demo_Speed`. It is converted in the 4 ms task and read by a 20 ms
function. The steps are those of the reference package. The tasks and cores are the invented ones from above.

![A received signal is copied into the PDU buffer and unpacked on core A, converted on core B, and copied again by a 20 ms task on core A](assets/01_com_services_package_tour-received-signal.svg)
*In this invented schedule the value crosses from core A to core B and back. Each step leaves its own copy behind.*

| # | Task and core | What happens | Copy left behind |
|---|---|---|---|
| 1 | FlexRay task for reception, core A | The FlexRay job list calls PduR, PduR calls `Com_RxIndication` | Com PDU buffer |
| 2 | Same task | The Com receive main function unpacks the PDU | Com signal buffer |
| 3 | Communication task, core B | The copy step calls `Com_ReceiveSignal` | Raw value |
| 4 | Same task | The conversion turns it into the application's unit | Task-local value |
| 5 | Same task, last call | The message send step writes it out | Global message |
| 6 | Application task, core A, first call | The message receive step fetches it | Reader's own copy |

Steps 5 and 6 come from `neomsgcp_copy.c`. It holds one pair of receive and send functions per task or
interrupt handler. A copy carries the reader in its name. The ending `__C<n>_<m>` holds the priority *n* and the
core number *m* of its task.

**How old can the value be?** Treat the three tasks as independent. After step 2 the signal waits at
most 4 ms for the task on core B. After step 5 it waits at most 20 ms for the reader's task. So the waiting
alone adds up to 4 + 20 = **24 ms**, plus the run time of the tasks. A reader late in the 20 ms task sees
the same copy as a reader at its start. The value does not get fresher inside one run.

**Finding a stale value.** Compare the copies from left to right in the table. The first one that is old
shows the step to look at. If the Com signal buffer is new and the raw value is old, the copy step
did not see a new reception. If the global is new and the reader's copy is old, the reading task has not
started again yet.

#### 4. Elsewhere

In a project that follows the AUTOSAR picture, the RTE generator writes the `Com_ReceiveSignal` calls
and the application uses `Rte_Read`. Scaling and default values are then RTE or Com settings. A vehicle
layer like this one is common where many older functions share global values. When you join a project,
count the calls in `Rte.c` first. It takes a minute and tells you which of the two worlds you are in.

**Related**
- [PDU concept and stack overview](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/01_pdu_concept_and_stack_overview.md)
- [Message-based data exchange](../../../10_RTE-and-Legacy-Processes/01_learning/07_message_based_data_exchange.md)
- [Generated task bodies](../../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md)
- [02 · Com](02_com.md)
- [07 · Vehicle communication layers](07_vehicle_communication_layers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
