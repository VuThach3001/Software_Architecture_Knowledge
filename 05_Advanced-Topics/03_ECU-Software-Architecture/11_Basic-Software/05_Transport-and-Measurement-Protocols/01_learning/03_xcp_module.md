---
id: ecu-bsw-transport-and-measurement-protocols-n-03-xcp-module
title: XCP module
kind: concept
packages: [NeoComPtc, NeoConf, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_XCP, section: "7.1, 7.2, 7.3, 8.4.1, 8.4.2, 8.4.3" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/XcpOnFr.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_Utils.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_DaqRam.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_QueHandling.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_Receive.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_Priv.h" }
    - { package: configuration_output, path: "_neoout/Xcp_Cfg.c" }
    - { package: configuration_output, path: "_neoout/Xcp_Cfg.h" }
    - { package: configuration_output, path: "_neoout/XcpOnFr_Cfg.c" }
    - { package: configuration_output, path: "_neoout/XcpOnFr_Cfg.h" }
    - { package: configuration_output, path: "_neoout/FrIf_PBcfg.c" }
    - { package: NeoConf, path: "NeoConf/NeoComPtc/Xcp" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C2_Q1_10ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C0_Q1_CalWup_10ms.c" }
status: draft
---

# Cornell Notes

## Topic: XCP module

### Cue Column
- What does one measured signal cost in RAM?
- Who decides when a measurement packet leaves the ECU?
- Why do several packets travel in one FlexRay PDU?
- Which file do you open for a command, for the queue, or for the bus?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  E["Event in a task"] -->|"sample"| Q["Queue in DAQ RAM"]
  Q -->|"one packet"| P["Protocol part"]
  P -->|"pointer"| X["FlexRay part<br/>packs packets into PDUs"]
  X -->|"trigger transmit"| F["FrIf"]
  F -.->|"confirmation"| X
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef os fill:#e0e0e0,color:#222222
  class Q,P,X svc
  class F ecu
  class E os
```
*Sampling and sending are separate. The task fills the queue. The FlexRay schedule empties it.*

XCP lets a tool read and write ECU memory and record signals. The recording feature is called DAQ. A
**DAQ list** contains ODTs (object descriptor tables), an **ODT** describes one packet, and an **ODT
entry** is one address and its length. The words, the events and the queue behaviour are explained in
the general topic [Measurement and Calibration](../../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md).
This note looks inside the module: its files, its RAM and its bus connection.

#### 2. In the Reference Package

##### Roles of the files

The folder `NeoComPtc/Xcp` follows a clear pattern. There are 46 command files (counted by file name).

| Files | Role |
|---|---|
| `Xcp_Cmd*.c` | one file per command |
| `Xcp_Receive.c`, `Xcp_Transmit.c` | protocol part: accept a packet, choose the next packet to send |
| `Xcp_DaqRam.c`, `Xcp_Utils.c` | divide the DAQ RAM |
| `Xcp_DaqEvent.c`, `Xcp_QueHandling.c` | sample at an event, manage the queue |
| `XcpOnFr.c`, `XcpOnCan.c`, `XcpOnEth.c`, `XcpOnCdd.c` | one transport part per bus type |
| Templates and callouts | project code, such as the timestamp source |

All four transport parts are in the folder, but only FlexRay is switched on. The other three compile to
nothing. The protocol part does not know the bus. It calls the transport part through a function table in
`_neoout/Xcp_Cfg.c`.

##### Two transport entries, one session

| | Entry 1 | Entry 2 |
|---|---|---|
| Longest command and data packet | 40 bytes | 8 bytes |
| Timestamp in DAQ data | 4 bytes | none |
| Receive / transmit PDUs | 9 / 9 | 1 / 1 |
| DAQ RAM it may request | 5,500 bytes | 5,500 bytes |

Both are generated for FlexRay. But FrIf has receive routes only for the 9 PDUs of entry 1, so in this
build a tool connects through entry 1. The module has only one protocol instance, so only one entry could
hold a connection at a time. This is why both can ask for the same 5,500 bytes.

##### The DAQ RAM

The tool sends the number of lists, ODTs and entries. The module then divides one static array of
5,500 bytes. The parts lie one behind the other:

| Order | Part | Size |
|---|---|---|
| 1 | List descriptions | 24 bytes per DAQ list |
| 2 | ODT descriptions | 6 bytes per ODT |
| 3 | Entry addresses | 4 bytes per entry |
| 4 | Entry lengths | 1 byte per entry |
| 5 | Priority order | 2 bytes per DAQ list |
| 6 | Queues | 40 bytes per queue place (entry 1) |

Parts 2 and 5 start at an even address, and parts 3 and 6 at a multiple of four. A list with *n* ODTs
gets **2n + 1** queue places: two samples and one place that separates full from empty. The 5 ms event is
configured with 50 % more, but note that no task calls this event here.

A signal of 4 bytes therefore costs 5 bytes of description, and about 8 bytes or more in the queue.

##### From packet to PDU

`Xcp_FrTransmit` only stores a pointer to the packet. The real work happens in `Xcp_FrMainFunctionTx`.
No task calls it by name. `_neoout/FrIf_PBcfg.c` registers it as a callback in the job list of the
FlexRay interface, for the first job of each cycle. So it runs once per 5 ms and does this:

1. Take the waiting packet and find a free transmit PDU that allows this packet type.
2. Copy the packet into the PDU, behind its length byte. The first packet also gets a 3-byte header
   with node address, counter and fill byte.
3. Confirm the packet to the protocol part, which immediately provides the next one. Repeat.
4. When there is no packet or no space left, give all filled PDUs to FrIf.

Each PDU is then blocked. FrIf fetches the bytes shortly before the slot (trigger transmit), and the
transmit confirmation makes the PDU free again.

| Transmit PDUs of entry 1 | Length | Used for |
|---|---|---|
| 1 | 170 bytes | responses, errors, events |
| 4 | 170 bytes | variable, DAQ allowed |
| 4 | 44 bytes | variable, DAQ allowed |

A variable PDU can be given to another packet type by the tool, with a FlexRay-specific command.

##### Standard and package side by side

| Question | Standard | Package |
|---|---|---|
| Bus | CAN, FlexRay or Ethernet | FlexRay only |
| Several packets in one frame | must be possible on FlexRay | switched on, packets start at a multiple of 4 |
| Hardware buffers | reserved for XCP | separate PDUs for XCP, planned in the FrIf configuration |

`Xcp_MainFunction` runs every 10 ms on core 2. In the calibration wake-up mode, a 10 ms task on core 0
calls it. It does background work, such as ending a connection. It does not send the DAQ packets.

#### 3. Worked Example

A tool records **60 signals of 4 bytes** at the 10 ms event through entry 1. The number is invented.

**ODTs.** Each packet starts with one byte of packet number. The first packet also has the timestamp.

- First ODT: 40 − 1 − 4 = 35 bytes → 8 signals.
- Next ODTs: 40 − 1 = 39 bytes → 9 signals each.
- 8 + 5 × 9 + 7 = 60 → **7 ODTs**.

**RAM.**

| Part | Calculation | End |
|---|---|---|
| List | 24 | 24 |
| ODTs | 7 × 6 = 42 | 66, aligned to 68 |
| Addresses | 60 × 4 = 240 | 308 |
| Lengths | 60 | 368 |
| Priority | 2 | 370, aligned to 372 |
| Queue | (2 × 7 + 1) × 40 = 600 | **972** |

The queue takes 62 % of the RAM. Five such lists need 4,844 bytes and fit. Six need 5,808 bytes and do
not. (The parts are aligned once for all lists, so five lists need less than 5 × 972.)

**PDUs.** Six packets are 1 + 36 = 37 bytes long: the first has 1 + 4 + 32. The last has 1 + 28 = 29. With the
length byte and the alignment, a 37-byte packet takes 40 bytes. After the 3-byte header, four of
them fit into a 170-byte PDU (3 + 4 × 40 = 163). The other three packets go into the second PDU. So one
sample leaves in **two PDUs**, at the next call after the event.

**Upper limit.** Three full 40-byte packets fit into a long PDU and one into a short PDU. If all eight
variable PDUs are free, that gives 4 × 3 + 4 × 1 = 16 packets per 5 ms cycle.

#### 4. Elsewhere

On CAN, a packet has at most 8 bytes and uses one frame, so nothing is packed. The same 60 signals would need
many more ODTs and many more queue places. On Ethernet, one packet can be much longer, and several
packets share a datagram. The protocol part of the module stays the same in both cases.

**Related**
- [02 · FlexRay transport layer](02_flexray_transport_layer.md)
- [General · Measurement and Calibration](../../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)
- [Calibration and Measurement](../../15_Calibration-and-Measurement/README.md)
- [Package page · Communication Stack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
