---
id: ecu-bsw-transport-and-measurement-protocols-n-01-can-transport-layer
title: CAN transport layer
kind: flow
packages: [NeoComPtc, NeoComDia, NeoComServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANTransportLayer, section: "7.3.1, 7.3.3, 7.3.7, 9.5" }
    - { release: R19-11, document: SWS_PDURouter, section: "7.1.3.2.2, 7.1.3.2.4" }
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.2.1, 7.3.4.2.2, 7.3.4.2.3" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/CanTp/CanTp.c" }
    - { package: NeoComPtc, path: "NeoComPtc/CanTp/CanTp_Prv.c" }
    - { package: configuration_output, path: "_neoout/CanTp_Cfg.c" }
    - { package: configuration_output, path: "_neoout/CanTp_Cfg.h" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: NeoComServices, path: "NeoComServices/PduR/PduR_Gateway_TpRx.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_StartOfReception.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_CopyRxData.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_RxIndication.c" }
status: reviewed
---

# Cornell Notes

## Topic: CAN transport layer

### Cue Column
- Which parts of a segmented reception run in an interrupt, and which wait for a task?
- Who stores the message while the frames arrive?
- What dominates the time of a 200-byte request?
- When do two connections need their own channels?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  F["CAN frame"] -->|"receive interrupt"| T["CanTp<br/>state of one channel"]
  T -->|"copy payload"| R["PduR<br/>select destination"]
  R --> D["Dcm buffer"]
  R --> G["Gateway buffer"]
  R --> C["Complex driver"]
  T -.->|"flow control, cyclic task"| F
  classDef svc fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#4a3c00
  class T,R,D,G svc
  class C cdd
```
*CanTp keeps only the state of a transfer. The payload goes straight to the buffer of the destination.*

The CAN transport layer (CanTp) splits a long message into CAN frames and joins them again. The
receiver answers a first frame (FF) with a flow control frame (FC). The FC carries the **block size**
(BS), the number of consecutive frames (CF) allowed before the next FC, and the **separation time**
(STmin), the minimum pause between two CFs. The frame types, the buffer calls and the timers are
explained in [08 · CAN transport layer](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/08_can_transport_layer.md).
This note shows where these things live in the package and how to calculate with them.

#### 2. In the Reference Package

##### What is configured

The generated tables are in `_neoout/CanTp_Cfg.c`, the switches in `CanTp_Cfg.h`. One **N-SDU** is one
message direction of one connection. The table shows an **invented** configuration for the small ECU with
two CAN buses that the topic [CAN Stack](../../03_CAN-Stack/01_learning/01_can_package_tour.md) also uses. A
tester is connected to bus A. A small node, the sub-node, is connected to bus B.

| Item | Example | Where the meaning is defined |
|---|---|---|
| Rx N-SDUs | 4: functional request, physical request, request for the sub-node, response of the sub-node | Project |
| Tx N-SDUs | 3: own response, response of the sub-node to the tester, request to the sub-node | Project |
| BS | 8 | ISO 15765-2: 0 means "no more FC", 1 to 255 are frames |
| STmin | 10 ms | ISO 15765-2: 0 to 127 ms, or 100 to 900 µs |
| Timeouts `N_As`, `N_Ar`, `N_Bs`, `N_Cr` | 1,000 ms | The values given in ISO 15765-2 |
| CanTp main function | every 5 ms | Project |

BS and STmin belong to the **receiver**. It tells the sender how fast it may go. The sender's own
configuration has no influence on them.

##### Channels

A channel owns the state machine, the timers and the counters of a transfer. The standard links each N-SDU
to exactly one channel, but several N-SDUs may share a channel (7.3.7). A channel handles one transfer at a
time. So the design question is: **which transfers must be possible at the same time?**

| Transfers in the example | Own channel? |
|---|---|
| Request to this ECU while the sub-node sends a response | Yes, they can overlap |
| Functional and physical request to this ECU | Depends on what the testers of the project do |

Every extra channel costs RAM. Every shared channel puts transfers in a row.

##### Where the messages go

PduR has one route for each receive N-SDU. There are three kinds of destination:

- **Dcm.** Requests to this ECU.
- **Gateway.** PduR forwards the message to another transport layer, for example from bus A to bus B.
- **Complex driver.** The ECU itself is the diagnostic client of another node, and a driver evaluates the
  response.

CanTp has no message buffer in any of the three cases (7.3.3). The destination provides the memory. For a
gateway route the standard offers two ways:

| Way | When does the second transfer start? | Buffer |
|---|---|---|
| Direct gatewaying (7.1.3.2.2) | After the last frame of the first transfer | Must hold the complete message |
| On the fly (7.1.3.2.4) | When a configured number of bytes has arrived | Can be smaller |

The first way is simple and slower. The second is faster, but the two buses must fit together in speed.

##### Which context does the work

| Step | Context |
|---|---|
| Handle a received FF or CF, check the sequence number, copy the payload | CAN receive interrupt |
| Send FC | `CanTp_MainFunction` |
| Send a CF | the same main function |
| Handle the complete request | `Dcm_MainFunction` |

The third row sets a lower limit on speed. If a main function sends one CF per call, the pause between two
CFs is at least one period, even when the receiver allows STmin 0.

##### Buffer and block size

| Question | Standard |
|---|---|
| Buffer too small for the next block | Ask again until `N_Br` ends, then send WAIT, up to a configured maximum (7.3.1) |
| BS and STmin in later flow controls | Same values for the whole reception (7.3.1) |
| Message longer than the destination allows | The destination reports an overflow at the FF, and the FC tells it to the sender (7.3.1) |

For a Dcm request the free buffer does not limit a block in this package. `Dcm_StartOfReception` checks the
total length once, when the FF arrives. If it accepts, the buffer is large enough for the whole message.

#### 3. Worked Example

![Four stages: the first frame arrives in an interrupt, a cyclic task sends flow control, 28 consecutive frames follow with 10 ms pauses, and Dcm handles the complete request in its task](assets/01_can_transport_layer-segmented-request.svg)
*Most of the time is spent in stage 3, in the pauses the receiver asked for.*

A tester sends a physical request of **200 bytes** on bus A. All values are from the invented table above.
Dcm runs every 10 ms.

1. The FF carries 6 bytes. In the interrupt, CanTp calls `PduR_CanTpStartOfReception`. PduR forwards
   the call to Dcm, which accepts 200 bytes. CanTp then copies the first 6 bytes.
2. The next CanTp main call sends FC with BS 8.
3. 194 bytes remain. 27 full CFs carry 189 bytes and one more carries 5, so there are **28 CFs**.
4. After every 8 CFs the block is used up, and the next main call sends another FC. The blocks are
   8 + 8 + 8 + 4, so **4 FCs** are needed.
5. After CF 28, still in the interrupt, `Dcm_TpRxIndication` reports the end.
6. The next Dcm main call checks the request and calls the service.

| Part | Calculation | Time |
|---|---|---|
| Frames on the bus | 1 FF + 28 CF + 4 FC = 33 frames, assumed 0.25 ms each | 8.25 ms |
| STmin pauses | 7 + 7 + 7 + 3 = 24 pauses of 10 ms | 240 ms |
| Wait for the CanTp task | 4 × 0 to 5 ms | 0 to 20 ms |
| Wait for the Dcm task | 0 to 10 ms | 0 to 10 ms |
| **Total** | | **about 248 to 278 ms** |

The calculation assumes a tester that sends each frame as soon as it may. The pauses are more than
85 % of the total. What would help?

| Change | FCs | Pauses | Pause time |
|---|---|---|---|
| None: BS 8, STmin 10 ms | 4 | 24 | 240 ms |
| BS 0: no limit | 1 | 27 | 270 ms |
| STmin 1 ms | 4 | 24 | 24 ms |

A larger block saves FCs and task waits, but it adds pauses, because the wait for an FC replaces one pause.
Only a smaller STmin makes this transfer much faster. The receiver must then handle the frames at that speed.

#### 4. Elsewhere

With CAN FD, a frame can hold up to 64 bytes. The same 200 bytes then need only a few frames, and the
STmin pauses almost disappear. Another option is a transmit burst, in which one main call sends
several CFs. It removes the limit of one CF per period.

**Related**
- [02 · FlexRay transport layer](02_flexray_transport_layer.md)
- [04 · Diagnostic adaptation](04_diagnostic_adaptation.md)
- [General · CAN transport layer](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/08_can_transport_layer.md)
- [General · Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
- [Package page · Communication Stack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
