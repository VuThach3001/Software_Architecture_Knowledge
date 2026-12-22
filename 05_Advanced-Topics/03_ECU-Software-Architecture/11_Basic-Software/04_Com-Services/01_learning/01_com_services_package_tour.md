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
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_FrSyncnJob1.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C5_Q1_5ms.c" }
status: draft
---

# Cornell Notes

## Topic: Com services package tour

### Cue Column
- Which package turns a Com signal into a value the application reads?
- How many signals take the RTE route, and how many take the vehicle layer?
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

##### Who hands the signals to the application?

The AUTOSAR layered model puts the RTE on top of Com. So I counted the calls in the generated code.

| Reader or writer | Calls found | Where |
|---|---|---|
| RTE reads a signal | **1** `Com_ReceiveSignal` | `Rte.c`, inside a Com callback |
| RTE sends a signal | **0** `Com_SendSignal` | `Rte.c` |
| Vehicle layer reads | **1,068** single signals and **76** group signals | generated copy files |
| Vehicle layer writes | **254** single signals and **51** group signals | generated send files |
| Network-management user data | **25** `Com_SendSignal` | `NeoComCo` |
| Other modules write | **6** `Com_SendSignal` | `ComM`, `Nm`, two functions outside this topic |

*Counted by text match on the call, one signal id per call. The generated send header offers 87 helpers for
group signals. Only the 51 that are called are counted here.*

So the answer is: **both routes exist, and the vehicle layer carries nearly everything.** The RTE takes
one Com signal. It also serves the two large PDUs of LdCom through callbacks (note 05).

The configuration has 1,387 receive signals, group signals included. The vehicle layer reads
1,068 + 76 = 1,144 of them by name. That leaves 243 signals in 60 PDUs, most of them from the CAN sub-bus.

I looked for their readers in all sources, in the generated code and in the cross-reference table of the
linker map. Four of them have a read call elsewhere, and one of these is the RTE signal. The other **239
have no read call** in the linked program. This says something about calls, not about data: a module can
also take the bytes of a whole PDU in a Com callout, without reading any signal.

##### Which task runs what

| Step | Task | Core |
|---|---|---|
| FlexRay reception, then Com receive | `NeoTask_FrSyncnJob1` | 2 |
| FlexRay send | `NeoTask_FrSyncnJob3` | 2 |
| Com receive and send for CAN | `NeoTask_C5_Q1_5ms` | 5 |
| Conversion of most FlexRay PDUs | `NeoTask_C5_Q1_5ms` | 5 |
| Com receive and send for LIN, slower CAN conversions | `NeoTask_C2_Q1_10ms` | 2 |

*Read from the generated task bodies.*

Com's work for one bus and the conversion for that bus are separate calls. They can sit on different
cores. For most FlexRay signals they do.

#### 3. Worked Example

Follow one unnamed signal from a FlexRay PDU. It is converted in the 5 ms task and read by a 10 ms
function. I checked this chain on a real signal, from the call list down to both copy lines.

![A received signal is copied into the PDU buffer and unpacked on core 2, converted on core 5, and copied again by a 10 ms task on core 2](assets/01_com_services_package_tour-received-signal.svg)
*The value crosses from core 2 to core 5 and back. Each step leaves its own copy behind.*

| # | Task and core | What happens | Copy left behind |
|---|---|---|---|
| 1 | `NeoTask_FrSyncnJob1`, core 2 | The FlexRay job list calls PduR, PduR calls `Com_RxIndication` | Com PDU buffer |
| 2 | Same task | The Com receive main function unpacks the PDU | Com signal buffer |
| 3 | `NeoTask_C5_Q1_5ms`, core 5 | The copy step calls `Com_ReceiveSignal` | Raw value |
| 4 | Same task | The conversion turns it into the application's unit | Task-local value |
| 5 | Same task, last call | The message send step writes it out | Global message |
| 6 | `NeoTask_C2_Q1_10ms`, core 2, first call | The message receive step fetches it | Reader's own copy |

Steps 5 and 6 come from `neomsgcp_copy.c`. It holds 177 receive and 177 send functions, one pair per task
or interrupt handler. A copy carries the reader in its name: `__C8_2` means priority 8 on core 2.

**How old can the value be?** Treat the three tasks as independent. After step 2 the signal waits at
most 5 ms for the core-5 task. After step 5 it waits at most 10 ms for the reader's task. So the waiting
alone adds up to 5 + 10 = **15 ms**, plus the run time of the tasks. A reader late in the 10 ms task sees
the same copy as a reader at its start. The value does not get fresher inside one run.

**Finding a stale value.** Compare the copies from left to right in the table. The first one that is old
shows the step to look at. If the Com signal buffer is new and the raw value is old, the 5 ms copy step
did not see a new reception. If the global is new and the `__C8_2` copy is old, the reading task has not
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
