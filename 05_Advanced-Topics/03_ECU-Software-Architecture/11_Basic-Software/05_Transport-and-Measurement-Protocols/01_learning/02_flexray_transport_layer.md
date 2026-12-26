---
id: ecu-bsw-transport-and-measurement-protocols-n-02-flexray-transport-layer
title: FlexRay transport layer
kind: concept
packages: [NeoComPtc, NeoComServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_FlexRayARTransportLayer, section: "7.1.1, 7.1.2, 7.1.3, 7.1.4, 7.1.5, 7.2.2, 7.3, 7.4.2, 7.4.11, 7.4.11.2" }
    - { release: R19-11, document: SWS_PDURouter, section: "7.1.3.2.4" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/FrArTp/FrArTp.c" }
    - { package: NeoComPtc, path: "NeoComPtc/FrArTp/FrArTp_Prv.c" }
    - { package: NeoComPtc, path: "NeoComPtc/FrArTp/FrArTp_Reception.c" }
    - { package: NeoComPtc, path: "NeoComPtc/FrArTp/FrArTp_Transmission.c" }
    - { package: configuration_output, path: "_neoout/FrArTp_Cfg.c" }
    - { package: configuration_output, path: "_neoout/FrArTp_Cfg.h" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: FlexRay transport layer

### Cue Column
- What do a connection, a channel and a PDU pool each decide?
- Why does the same message need 86 data frames on one channel and 11 on another?
- How do you turn a timeout counted in main calls into milliseconds?
- Which modules receive the messages?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["Connection A"] --> K["Channel<br/>frame type, timeouts, flow control"]
  B["Connection B"] --> K
  K --> Q["Queue of active transfers"]
  Q -->|"next free N-PDU"| P["Tx PDU pool"]
  P -->|"trigger transmit"| I["FrIf"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  class A,B,K,Q,P svc
  class I ecu
```
*A connection says who talks to whom. Its channel says how. The pool says which frame slots can carry the data.*

The FlexRay AUTOSAR transport layer (FrArTp) does the same job as CanTp: it cuts a long message into
first and consecutive frames and controls the flow. Three ideas are different.

- **Addresses are in the payload.** A FlexRay slot does not name a connection, so each frame starts with
  the address of the target and of the source.
- **Connections share N-PDUs.** On CAN, a connection has its own frame identifier. Here the N-PDUs form a
  pool, and each active transfer takes the next free one.
- **Long frames are allowed.** Beside the ISO 15765-2 layout there is an extended layout for up to 254
  bytes per frame.

The CAN side is described in [08 · CAN transport layer](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/08_can_transport_layer.md).

#### 2. In the Reference Package

##### What is configured

`_neoout/FrArTp_Cfg.c` and `FrArTp_Cfg.h` hold the channels, the connections and the N-PDU pools. For this
note the **invented** example ECU of [note 01](01_can_transport_layer.md) gets a third bus, bus C: FlexRay with
a cycle of 10 ms.

| Channel (invented) | Connections | Layout | Used for |
|---|---|---|---|
| 1 | 2 | ISO | Requests to this ECU, and requests that PduR forwards to a CAN bus |
| 2 | 1 | Extended | Large messages |

The channel carries all common properties: layout, timeouts, flow control, and acknowledgement with or
without retry (7.1.3). A connection can be **1:1** or **1:n**. In a 1:n connection one sender talks to a
group, so there is no flow control (7.2.2).

A transmit pool can serve several channels. Then their frames take turns in the same N-PDUs. More N-PDUs in
the pool give more speed, but each one uses a slot in the FlexRay schedule.

Several connections of one channel may be active at the same time. How many is a parameter of the channel
(7.1.5). This differs from CanTp in note 01, where a channel handles one transfer at a time.

##### Layout decides the payload

With two-byte addresses, every frame starts with four address bytes. The protocol bytes follow. Their
number is defined by the standard (7.3): 1 or 2 for a single frame, 2 or 5 for a first frame, 1 for a
consecutive frame.

| Frame | ISO layout, 12-byte N-PDU | Extended layout, 64-byte N-PDU (invented size) |
|---|---|---|
| Single frame | 12 − 4 − 1 = 7 bytes | 64 − 4 − 2 = 58 bytes |
| First frame | 12 − 4 − 2 = 6 bytes | 64 − 4 − 5 = 55 bytes |
| Consecutive frame | 12 − 4 − 1 = 7 bytes | 64 − 4 − 1 = 59 bytes |

The ISO column equals classic CAN. That fits messages that continue on a CAN bus. The two transfers are
still independent of each other: PduR receives the message from one bus and starts a new transfer on the
other one (note 01).

##### Where the messages go

As for CanTp, PduR has one route per received message. The usual destinations are Dcm and the gateway. Large
signal groups can use the transport layer too; then the destination is Com or the module for large COM data.

##### Flow control

BS and STmin have the same purpose as on CAN. The values are chosen differently, because a slot appears only
at fixed times.

| | CAN | FlexRay |
|---|---|---|
| What sets the shortest distance of two CFs? | STmin | The slots of the N-PDUs in the pool |
| Typical use of STmin | Protects a slow receiver | Often 0, the schedule already sets the pace |
| Receiver needs time for its buffer | WAIT frame | WAIT frame, up to a configured maximum (7.4.11.2) |

##### Timeouts count main calls

The standard gives the timeouts in seconds. This FrArTp has no hardware timer. It counts calls of its main
function. So a generated timeout is a number of calls, and you need the real call rate to convert it.

Example with invented values: FlexRay tasks call the main function **twice per cycle** of 10 ms. One count is
then 5 ms on average.

| Timeout | Count | Time |
|---|---|---|
| `As`, `Ar` | 20 | 100 ms |
| `Bs` | 60 | 300 ms |
| `Cr` | 80 | 400 ms |

Whoever takes the cycle time of 10 ms for one count gets times that are twice too long. Always
check who calls the main function, and how often.

##### From queue to bus

A new transfer enters a queue. The main function takes the transfers in turn (round robin) and looks for
a free N-PDU in the pool. With **trigger transmit**, FrArTp first announces the
frame, and the FlexRay interface (FrIf) fetches the bytes shortly before the slot. The N-PDU becomes free
again after the transmit confirmation.

#### 3. Worked Example

A tester sends **600 bytes** on bus C. Each direction has one N-PDU per 10 ms cycle, and the receiver has
enough buffer, so it sends one FC. All values are invented.

| | Channel 1, ISO layout | Channel 2, extended layout |
|---|---|---|
| Payload of the FF | 6 | 55 |
| Rest | 594 | 545 |
| CFs | 594 / 7 → **85** | 545 / 59 → **10** |
| Data frames | 86 | 11 |
| With FC | **87 frames** | **12 frames** |
| Time, one frame after the other | 87 × 10 ms = **870 ms** | 12 × 10 ms = **120 ms** |

The last CF is short in both cases: 6 bytes on channel 1 (84 × 7 = 588) and 14 bytes on channel 2
(9 × 59 = 531).

Now the connection breaks after the FC. The receiver waits for a CF until `Cr` ends. 80 calls at two
calls per cycle are 40 cycles, so the reception ends after about 400 ms.

A message of 50 bytes needs no FF at all on channel 2. It fits into one single frame, because 50 is not
greater than 58. On channel 1 the same message needs one FF and 7 CFs: 6 + 6 × 7 = 48, and one more CF carries
the last 2 bytes.

What would two N-PDUs per cycle change? The 85 CFs of channel 1 could leave in pairs. The transfer then takes
about 1 + 1 + 43 = 45 cycles, or 450 ms.

#### 4. Elsewhere

AUTOSAR also specifies a FlexRay ISO transport layer (FrTp), which follows the FlexRay standard ISO 10681-2.
A project chooses one of the two for a connection, because their frame layouts are different. On Ethernet,
diagnostics use DoIP over TCP. TCP splits and repeats the data, so no transport layer of this type is
needed.

**Related**
- [01 · CAN transport layer](01_can_transport_layer.md)
- [03 · XCP module](03_xcp_module.md)
- [Other Buses](../../06_Other-Buses/README.md)
- [General · CAN transport layer](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/08_can_transport_layer.md)
- [Package page · Communication Stack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
