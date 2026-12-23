---
id: ecu-end-to-end-flows-n-02-can-signal-bus-to-application
title: CAN signal bus to application
kind: flow
packages: [NeoCanStack, NeoComServices, NeoComVeh, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.3.5.4" }
    - { release: R19-11, document: SWS_CANInterface, section: "7.21" }
  code:
    - { package: configuration_output, path: "_neoout/Can.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_RxIndication.c" }
    - { package: configuration_output, path: "_neoout/CanIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: NeoComServices, path: "NeoComServices/Com/Com_RxIndication.c" }
    - { package: NeoComServices, path: "NeoComServices/Com/Com_MainFunctionRx.c" }
    - { package: configuration_output, path: "_neoout/NeoComScl_NetMtrx_RxSignalCopy.c" }
    - { package: configuration_output, path: "_neoout/NeoComScl_Appl_SubSystemProc.c" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComCIL_Adapt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C5_Q1_5ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C2_Q1_10ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/neomsgcp/neomsgcp_copy.c" }
status: draft
---

# Cornell Notes

## Topic: CAN signal bus to application

### Cue Column
- Which four copies of one received value exist in RAM?
- Where does the work of the interrupt end?
- At which point does the raw number become a physical value?
- How do you find the first stage that holds the old value?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  B["Bus<br/>bits in a frame"] --> P["PDU buffer<br/>bytes"]
  P --> S["Signal buffer<br/>raw number"]
  S --> R["Raw variable"]
  R --> V["Application value<br/>physical"]
  V --> C["Copy of the reader"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class B mcal
  class P,S svc
  class R,V,C app
```
*The same value lies in several places. Each arrow is a copy, and each copy can be older than the one before.*

A CAN signal arrives as a few bits in a frame. The application wants a number with a unit. In between, the stack
unpacks, converts and copies. The general roles are in the notes on
[COM](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/02_com.md) and the
[CAN interface](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/04_can_interface.md). The packages are described in
[CAN stack](../../11_Basic-Software/03_CAN-Stack/README.md) and
[Com services](../../11_Basic-Software/04_Com-Services/README.md).

The most useful question for a wrong value is not "which module is broken?" but "**which copy is the first wrong one?**"

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant C as CAN interrupt, core 2
  participant M as Com buffers
  participant F as 5 ms task, core 5
  participant T as 10 ms task, core 2
  participant G as Global message
  participant R as Reader task
  C->>C: Can, CanIf, PduR
  C->>M: Com_RxIndication copies the bytes
  F->>M: Com main function unpacks the signals
  T->>M: Com_ReceiveSignal into a raw variable
  T->>T: convert with factor and offset
  T->>G: send step at the task end
  R->>G: receive step at the task start
```
*One interrupt and three tasks take part. No task calls the next one. Each comes in its own rhythm.*

##### The step table

| # | Where | Task or interrupt, core | The value here | What starts the next step |
|---|---|---|---|---|
| 1 | CAN controller | Hardware | Bits of an accepted frame in the receive FIFO | Receive interrupt |
| 2 | `_neoout/Can.c` | CAN interrupt, core 2 | Bytes, id and length | Call of `CanIf_RxIndication` |
| 3 | `CanIf_RxIndication.c` | Same | Same bytes, now with a PDU number | Call through a function table |
| 4 | PduR, table in `PduR_PBcfg.c` | Same | Same bytes | Call of `Com_RxIndication` |
| 5 | `Com_RxIndication.c` | Same | Bytes in the PDU buffer, and a flag | Nothing. The interrupt is done |
| 6 | `Com_MainFunctionRx.c` | `NeoTask_C5_Q1_5ms`, core 5 | Raw number in the signal buffer | Nothing. The value waits |
| 7 | `NeoComScl_NetMtrx_RxSignalCopy.c` | 5 ms on core 5 or 10 ms on core 2 | Raw variable | Next call in the same task |
| 8 | Conversion function of this PDU | Same | Physical value | Task end |
| 9 | Interface layer `NeoComCIL_…`, if needed | 5 ms, core 5, or other tasks | Adapted value | Task end |
| 10 | Message send step | End of the task | Global message | Start of the reader's task |
| 11 | Message receive step | Start of the reader's task | Private copy of the reader | The function runs |

##### Hand-over 1: one chain of calls in the interrupt

Steps 2 to 5 are one chain of function calls. `Can.c` reads the FIFO and calls `CanIf_RxIndication`. CanIf finds the
PDU, checks the length (SWS CANInterface 7.21) and looks into a small table of upper layers. For normal data the
entry is `PduR_CanIfRxIndication`. PduR has one row per PDU. For a normal PDU, the row leads to Com.

At the end of the chain Com copies the bytes and sets a flag. In the usual case the PDU is **deferred**: Com unpacks it
later (SWS COM 7.3.5.4). The other kind, *immediate*, would unpack the signals inside the interrupt.

##### Hand-over 2: the flag

The main function for the CAN bus runs in the 5 ms task on core 5. It finds the flag, clears it and unpacks all
signals of the PDU. The core changes here for the first time: the interrupt ran on core 2.

##### Hand-over 3: a second collection

The application does not read Com's signal buffer. The vehicle layer `NeoComVeh` fetches the signals with
`Com_ReceiveSignal`. The conversions for CAN run in cyclic tasks. A conversion in the
task of the Com main function can follow directly after it. In another task it waits for the next run.

Each PDU has its own generated conversion file. The factor and the offset stand there. Here the number gets its unit.

##### Hand-over 4: the message

The converted value is still private to the task. The send step at the end of the task publishes it. A reader
gets it with the receive step at the start of its own task. The code for both is in `neomsgcp_copy.c`.

##### Where would I look?

Set the value on the bus to a new, unusual number. Then read the copies from left to right. The **first old one**
marks the step that did not run.

| First wrong place | Look at |
|---|---|
| Not in the PDU buffer | Bus trace, controller filter, PDU table of CanIf, PDU group in Com |
| PDU buffer right, signal buffer old | Does the 5 ms task on core 5 run? |
| Signal buffer right, raw variable old | Is this PDU switched on in this configuration? |
| Raw variable right, value wrong | Factor and offset in the signal mapping |
| Value right in the global message, reader sees another | Copy of the reader's task: age, or another writer |

A project can also protect a message against errors on the way.
[Protected communication](../../11_Basic-Software/07_Protected-Communication/README.md) explains the idea. It adds
a step between 5 and 8, and this note leaves it out.

#### 3. Worked Example

Everything here is **invented**: another control unit sends a temperature. The network says factor 0.5 and offset −40.
The frame has 8 bytes on a bus with 500 kbit/s.

**The value**

| Place | Content |
|---|---|
| Byte in the frame | `C8` |
| Signal buffer and raw variable | 200 |
| Application value | 200 × 0.5 − 40 = **60 °C** |

**The time.** A frame with 8 bytes and an 11-bit id has 111 bits with the gap: 47 + 64. This assumes no stuff bits. At 500 kbit/s it needs
111 ÷ 500 = 0.222 ms. The reader is a function in the 100 ms task.

| Wait | Shortest | Longest |
|---|---|---|
| Frame on the bus | 0.2 ms | 0.2 ms |
| Interrupt chain | short | short |
| 5 ms task, unpack | 0 ms | 5 ms |
| 10 ms task, convert | 0 ms | 10 ms |
| 100 ms task, read | 0 ms | 100 ms |
| **Sum** | **0.2 ms** | **115.2 ms** |

The run time of the tasks comes on top. The bus needs less than 1 % of the longest time.

**A test.** You change the value on the bus from 60 °C to 65 °C and stop the ECU after a while:

| Place | Content | New? |
|---|---|---|
| PDU buffer | `D2` = 210 | yes |
| Signal buffer | 210 | yes |
| Raw variable | 200 | **no** |
| Application value | 60 °C | no |

Check: (65 + 40) ÷ 0.5 = 210. The first old place is the raw variable. So the interrupt and Com are fine. Either the
10 ms task has not run since the main function, or the copy step skips this PDU. Let the ECU run for another 10 ms. If the
raw variable is still 200, look for the switch of the PDU.

#### 4. Elsewhere

In a standard AUTOSAR design the RTE takes the place of steps 7 to 11. A component calls `Rte_Read`, and the RTE
calls `Com_ReceiveSignal` or uses a buffer that it fills in a callback of Com. The conversion is then part of the port,
and there are fewer copies to search. The vehicle layer here, however, keeps the network names away from the application.

**Related**
- [03 · CAN signal application to bus](03_can_signal_application_to_bus.md): the way back
- [10 · Diagnostic request to response](10_diagnostic_request_to_response.md): the same interrupt, another branch
- [Message-based data exchange](../../10_RTE-and-Legacy-Processes/01_learning/07_message_based_data_exchange.md)
- [PDU router](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/03_pdu_router.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
