---
id: ecu-bsw-transport-and-measurement-protocols-n-01-can-transport-layer
title: CAN transport layer
kind: flow
packages: [NeoComPtc, NeoComDia, NeoComServices, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_CANTransportLayer, section: "7.3.1, 7.3.3, 7.3.7, 9.5" }
    - { release: R19-11, document: SWS_PDURouter, section: "7.1.3.2.4" }
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.2.1, 7.3.4.2.2, 7.3.4.2.3" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/CanTp/CanTp.c" }
    - { package: NeoComPtc, path: "NeoComPtc/CanTp/CanTp_Prv.c" }
    - { package: NeoComPtc, path: "NeoComPtc/CanTp/CanTp_Prv.h" }
    - { package: configuration_output, path: "_neoout/CanTp_Cfg.c" }
    - { package: configuration_output, path: "_neoout/CanTp_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Can_Cfg.h" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/PduR_Cfg.c" }
    - { package: configuration_output, path: "_neoout/PduR_BufferPool_Cfg.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_Dsl.c" }
    - { package: NeoComServices, path: "NeoComServices/PduR/PduR_Gateway_TpRx.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_StartOfReception.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_CopyRxData.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_RxIndication.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_2ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C5_Q1_5ms.c" }
status: draft
---

# Cornell Notes

## Topic: CAN transport layer

### Cue Column
- Which parts of a segmented reception run in an interrupt, and which wait for a task?
- Who stores the message while the frames arrive?
- What dominates the time of a 200-byte request?
- What happens when two connections want the same channel?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  F["CAN frame"] -->|"receive interrupt"| T["CanTp<br/>state of one channel"]
  T -->|"copy payload"| R["PduR<br/>select destination"]
  R --> D["Dcm buffer"]
  R --> G["Gateway buffer"]
  R --> C["Complex driver"]
  T -.->|"flow control, 2 ms task"| F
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
This note shows how one real configuration uses them.

#### 2. In the Reference Package

##### What is configured

The numbers come from the generated tables in `_neoout/CanTp_Cfg.c` and the switches in
`CanTp_Cfg.h`. One N-SDU is one message direction of one connection.

| Item | Value |
|---|---|
| Rx N-SDUs / Tx N-SDUs | 11 / 10 |
| Channels | 6, of which the tables use 4 |
| N-PDU length | 8 bytes, always padded; CAN FD support is off |
| Rx flow control | BS **15**, STmin **5 ms**, no WAIT frames |
| Rx timeouts | `N_Ar` 25 ms, `N_Br` 2 ms, `N_Cr` 150 ms |
| Tx timeouts | `N_As` 25 ms, `N_Bs` 75 ms, `N_Cs` 26 ms |

All receive connections share one parameter set, so every tester and every sub-node sees the same BS
and STmin.

##### Channels are shared

A channel owns the state machine, the timers and the counters of a transfer.

| Traffic | N-SDUs | Channel use |
|---|---|---|
| Messages from nodes on the sub-bus | 9 Rx | one common Rx channel |
| Messages to nodes on the sub-bus | 9 Tx | one common Tx channel |
| Requests to this ECU | 2 Rx: functional and physical | one common Rx channel |
| Responses of this ECU | 1 Tx | one channel |

Only one message per channel can be in progress. A new FF on the *same* connection replaces the
running reception. A frame that starts a message on *another* connection of a busy channel is not
accepted. This follows section 7.3.7 of the specification. The design saves RAM, and it means that
sub-node transfers in one direction happen one after the other.

##### Where the messages go

PduR has one route for each of the 11 receive N-SDUs (entries counted in `_neoout/PduR_PBcfg.c`):

- **6 go to the gateway.** They are forwarded to FlexRay (note 02).
- **3 go to a complex driver.** Here the ECU itself is the diagnostic client of a sub-node.
- **2 go to Dcm.** These are the functional and the physical request to this ECU.

CanTp has no message buffer in any of the three cases. The destination provides the memory:

| Owner | Buffer |
|---|---|
| Dcm | One static array of 8,193 bytes. All four protocols share it, for request and response. UDS on CAN may use 4,095 bytes, the other three 8,191. |
| PduR gateway | 12 static buffers of 4,095 bytes, one per route, together 49,140 bytes |
| CanTp | None. A sent frame is built in 8 bytes on the stack. |

The gateway routes use the default threshold, and forwarding on the fly is not configured for them. PduR
therefore stores the complete message and starts to send only after the last frame has arrived. Two
shared buffer pools are generated too, but no route refers to them.

##### Which context does the work

| Step | Context |
|---|---|
| Handle a received FF or CF, check the sequence number, copy the payload | CAN receive interrupt, core 2 |
| Send FC | `CanTp_MainFunction`, 2 ms task on core 1 |
| Send a CF | the same main function, one CF per channel and call |
| Handle the complete request | `Dcm_MainFunction`, 5 ms task on core 5 |

The third row sets a lower limit on speed. Even if a tester allows STmin 0, this ECU sends at most one
CF every 2 ms on a channel.

##### Standard and package side by side

| Question | Standard | Package |
|---|---|---|
| Buffer too small for the next block | Ask again until `N_Br` ends, then send WAIT, up to a configured maximum | The maximum is 0. The reception ends with `E_NOT_OK` and no WAIT frame is sent. |
| BS in later flow controls | Same value for the whole reception | Same. The value is fixed at the first permission to send. |
| Size of a block | Must fit the free buffer | 15 if the rest of the message fits. Otherwise the number of full CFs that fit, at most 15. |

For a Dcm request the buffer never limits a block. `Dcm_StartOfReception` checks the total length once.
A request above the limit of its protocol is refused at the FF, and the FC then reports an overflow.
Otherwise Dcm reports the total message length as the free size.

#### 3. Worked Example

![Four stages: the first frame arrives in an interrupt, a 2 ms task sends flow control, 28 consecutive frames follow with 5 ms pauses, and Dcm handles the complete request in its 5 ms task](assets/01_can_transport_layer-segmented-request.svg)
*Most of the time is spent in stage 3, in the pauses the ECU asked for.*

A tester sends a physical request of **200 bytes**. The length is invented. BS and STmin are the
configured values.

1. The FF carries 6 bytes. In the interrupt, CanTp calls `PduR_CanTpStartOfReception`. PduR forwards
   the call to Dcm, which accepts 200 bytes. CanTp then copies the first 6 bytes.
2. The next 2 ms main call asks for the free buffer with a zero-length copy and sends FC with BS 15.
3. 194 bytes remain. 27 full CFs carry 189 bytes and one more carries 5, so there are **28 CFs**.
4. After CF 15 the block is used up. The next main call sends the second FC. The last 13 CFs follow.
5. After CF 28, still in the interrupt, `Dcm_TpRxIndication` reports the end. Dcm starts its response timer P2.
6. The next 5 ms Dcm main call checks the request and calls the service.

| Part | Calculation | Time |
|---|---|---|
| Frames on the bus | 1 FF + 28 CF + 2 FC = 31 frames, assumed 0.25 ms each | 7.75 ms |
| STmin pauses | (15 − 1) + (13 − 1) = 26 pauses of 5 ms | 130 ms |
| Wait for the CanTp task | 2 × 0 to 2 ms | 0 to 4 ms |
| Wait for the Dcm task | 0 to 5 ms | 0 to 5 ms |
| **Total** | | **about 138 to 147 ms** |

The calculation assumes a tester that sends each frame as soon as it may. The pauses are more than
85 % of the total. A larger block size would save one FC and one task wait, but it would add one pause.
Only a smaller STmin makes this transfer much faster.

#### 4. Elsewhere

With CAN FD, a frame can hold up to 64 bytes. The same 200 bytes then need only a few frames, and the
STmin pauses almost disappear. Another option is a transmit burst, in which one main call sends
several CFs. CanTp in this package has a switch for it, but the switch is off.

**Related**
- [02 · FlexRay transport layer](02_flexray_transport_layer.md)
- [04 · Diagnostic adaptation](04_diagnostic_adaptation.md)
- [General · CAN transport layer](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/08_can_transport_layer.md)
- [General · Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
- [Package page · Communication Stack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
