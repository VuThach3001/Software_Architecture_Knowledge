---
id: ecu-bsw-transport-and-measurement-protocols-n-02-flexray-transport-layer
title: FlexRay transport layer
kind: concept
packages: [NeoComPtc, NeoComServices, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_FlexRayARTransportLayer, section: "7.1.1, 7.1.2, 7.1.3, 7.1.4, 7.2.2, 7.3.2.2, 7.3.3.2, 7.3.4, 7.4.2, 7.4.11, 7.4.11.2" }
    - { release: R19-11, document: SWS_PDURouter, section: "7.1.3.2.4" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/FrArTp/FrArTp.c" }
    - { package: NeoComPtc, path: "NeoComPtc/FrArTp/FrArTp_Prv.c" }
    - { package: NeoComPtc, path: "NeoComPtc/FrArTp/FrArTp_Reception.c" }
    - { package: NeoComPtc, path: "NeoComPtc/FrArTp/FrArTp_Transmission.c" }
    - { package: configuration_output, path: "_neoout/FrArTp_Cfg.c" }
    - { package: configuration_output, path: "_neoout/FrArTp_Cfg.h" }
    - { package: configuration_output, path: "_neoout/FrIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_FrSyncnJob1.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_FrSyncnJob2.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_FrSyncnJob3.c" }
status: draft
---

# Cornell Notes

## Topic: FlexRay transport layer

### Cue Column
- What do a connection, a channel and a PDU pool each decide?
- Why does the same message need 86 data frames on one channel and 3 on another?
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

##### Size of the configuration

`_neoout/FrArTp_Cfg.h` and `FrArTp_Cfg.c` contain 5 channels, 17 connections, 24 receive N-PDUs and
only 3 transmit N-PDUs. Twelve connections are 1:1. The other five are 1:n: one sender talks to a group,
so there is no flow control. Acknowledgement with retry, an option of this protocol, is off.

| Channel | Connections | Layout | Comment |
|---|---|---|---|
| 0 | 1 | extended | up to 248 bytes out and 54 bytes in per single frame |
| 1 | 1 | extended | 1:n, receive only |
| 2 | 7 | ISO | requests to this ECU |
| 3 | 2 | extended | large requests in, short frames out |
| 4 | 6 | ISO | gateway to the sub-bus |

Each transmit pool here holds a single N-PDU, and channels 2 and 3 use the same one. This is allowed
because a pool can serve more than one channel. It also means that their responses and flow controls
take turns in one N-PDU.

All connections of a channel may be active at the same time. This differs from CanTp in note 01, where a
channel handles one message at a time.

##### Layout decides the payload

With two-byte addresses, every frame starts with four address bytes. The protocol bytes follow. The
table shows what is left in two N-PDU sizes used here.

| Frame | ISO layout, 12-byte N-PDU | Extended layout, 246-byte N-PDU |
|---|---|---|
| Single frame | 7 bytes | 240 bytes |
| First frame | 6 bytes | 237 bytes |
| Consecutive frame | 7 bytes | 241 bytes |

The ISO column equals classic CAN. That fits channel 4, because its messages continue on CAN. The two
transfers are still independent: PduR stores the whole message before it sends the first frame on the
other bus.

##### Where the messages go

`_neoout/PduR_PBcfg.c` lists 17 receive routes for FrArTp: 9 to Dcm, 6 to the gateway, 1 to Com and
1 to the module for large COM data. The gateway table has 12 entries: the 6 requests from FlexRay to
CAN and their 6 responses from CAN to FlexRay. The buffers are described in note 01.

##### Flow control

BS and STmin are both 0. If the receiver has room for the rest of the message, it sends one FC, and all
CFs may follow. If the buffer is smaller, it grants the number of CFs that fit.

| | CanTp here | FrArTp here |
|---|---|---|
| BS | 15 | 0: no limit when the buffer is large enough |
| STmin | 5 ms | 0 |
| WAIT frames | none | up to 15 on four of the five channels |
| What limits speed | STmin | N-PDUs per FlexRay cycle |

##### Timeouts count main calls

FrArTp has no hardware timer. It counts calls of its main function. Three generated tasks call it, and
each task runs once in a FlexRay cycle of 5 ms. So the main function runs **three times per cycle**, and
one count is about 1.67 ms on average.

| Timeout, channels 2 to 4 | Count | Time |
|---|---|---|
| `As`, `Ar` | 15 | about 25 ms |
| `Bs` | 45 | about 75 ms |
| `Cr` | 90 | about 150 ms |
| `Cs` | 3 | about 5 ms |

The first three times equal the CanTp timeouts in note 01. Channels 0 and 1 have longer ones: 60 counts
(100 ms) for `As` and `Ar`, 600 counts (1 s) for `Bs` and `Cr`. The header also contains a constant for a main
cycle of 5 ms. If you use it for the conversion, every time comes out three times too long. Always
check who calls the main function.

##### From queue to bus

A new transfer enters a queue. The main function takes the transfers in turn (round robin) and looks for
a free N-PDU in the pool. All three transmit N-PDUs use **trigger transmit**: FrArTp first announces the
frame, and the FlexRay interface (FrIf) fetches the bytes shortly before the slot. The N-PDU becomes free
again after the transmit confirmation.

#### 3. Worked Example

A tester sends **600 bytes**. The length is invented, and so is the assumption that each direction has one
N-PDU per 5 ms cycle. The receiver has enough buffer, so it sends one FC.

| | Channel 2, ISO layout | Channel 3, extended layout |
|---|---|---|
| Payload of the FF | 6 | 237 |
| Rest | 594 | 363 |
| CFs | 594 / 7 → **85** | 363 / 241 → **2** |
| Data frames | 86 | 3 |
| With FC | **87 frames** | **4 frames** |
| Time, one frame after the other | 87 × 5 ms = **435 ms** | 4 × 5 ms = **20 ms** |

The last CF is short in both cases: 6 bytes on channel 2 (84 × 7 = 588) and 122 bytes on channel 3.

Now the connection breaks after the FC. The receiver waits for a CF until `Cr` ends. 90 calls at three
calls per cycle are 30 cycles, so the reception ends after about 150 ms.

A message of 200 bytes needs no FF at all on channel 3. It fits into one single frame, because 200 is not
greater than 240. In note 01 the same length needed 31 frames on CAN.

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
