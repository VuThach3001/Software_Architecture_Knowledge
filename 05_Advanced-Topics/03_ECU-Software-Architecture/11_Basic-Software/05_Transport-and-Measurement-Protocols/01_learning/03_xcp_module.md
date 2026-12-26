---
id: ecu-bsw-transport-and-measurement-protocols-n-03-xcp-module
title: XCP module
kind: concept
packages: [NeoComPtc]
sources:
  spec:
    - { release: R19-11, document: SWS_XCP, section: "7.1, 7.2, 7.3, 8.4.1, 8.4.2, 8.4.3" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/XcpOnFr.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_Utils.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_DaqRam.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_QueHandling.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_Receive.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_Transmit.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_DaqEvent.c" }
status: reviewed
---

# Cornell Notes

## Topic: XCP module

### Cue Column
- Which part of a recording needs the most RAM?
- Who decides when a measurement packet leaves the ECU?
- Why does the same recording need more packets on CAN?
- Which file do you open for a command, for the queue, or for the bus?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  E["Event in a task"] -->|"sample"| Q["Queue in RAM"]
  Q -->|"one packet"| P["Protocol part"]
  P -->|"pointer"| X["Transport part<br/>puts packets into PDUs"]
  X --> F["Bus interface"]
  F -.->|"confirmation"| X
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef os fill:#e0e0e0,color:#222222
  class Q,P,X svc
  class F ecu
  class E os
```
*Sampling and sending are separate. The task fills the queue. The bus empties it.*

XCP lets a tool read and write ECU memory and record signals. The recording feature is called DAQ. A
**DAQ list** contains ODTs (object descriptor tables), an **ODT** describes one packet, and an **ODT
entry** is one address and its length. The words, the events and the queue behaviour are explained in
the general topic [Measurement and Calibration](../../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md).
This note looks inside the module: its files, its queue and its bus connection.

#### 2. In the Reference Package

##### Roles of the files

The folder `NeoComPtc/Xcp` follows a clear pattern.

| Files | Role |
|---|---|
| `Xcp_Cmd*.c` | one file per command |
| `Xcp_Receive.c`, `Xcp_Transmit.c` | protocol part: accept a packet, choose the next packet to send |
| `Xcp_DaqRam.c`, `Xcp_Utils.c` | divide the RAM for the recording |
| `Xcp_DaqEvent.c`, `Xcp_QueHandling.c` | sample at an event, manage the queue |
| `XcpOnFr.c`, `XcpOnCan.c`, `XcpOnEth.c`, `XcpOnCdd.c` | one transport part per bus type |
| Templates and callouts | project code, such as the timestamp source |

The protocol part does not know the bus. It calls the transport part through a table of functions. So a new
bus needs a new transport part, and the command files stay as they are. A project chooses the transport
parts in its configuration.

##### What a recording needs in RAM

The tool sends the number of lists, ODTs and entries. The module then divides one block of RAM, one part
behind the other:

| Part | Grows with |
|---|---|
| Descriptions of lists and ODTs | number of lists and ODTs |
| Addresses and lengths of the entries | number of signals |
| Queue of samples | number of ODTs × packet length × stored samples |

The queue is usually the largest part, because it stores whole packets. It must hold more than one
sample. The next sample may come before the last packet of the previous one has left.

##### From packet to bus

The protocol part and the transport part work like a producer and a consumer:

1. The event in a task copies the signals into the queue. This is short, so the task loses little time.
2. The protocol part offers the oldest packet to the transport part.
3. The transport part copies it into a free PDU and confirms it. The protocol part offers the next one.
4. The transport part gives the PDU to the bus interface. The transmit confirmation makes it free again.

The bus decides how step 3 looks:

| Bus | Packets per frame | Who starts the sending? |
|---|---|---|
| CAN | One packet of at most 8 bytes (classic CAN) | The transport part, as soon as a PDU is free |
| FlexRay | Several packets in one PDU | The schedule of the bus. FrIf calls the transport part from its job list |
| Ethernet | Several packets in one datagram | The transport part, over the socket adaptor |

On FlexRay the frame is sent by **trigger transmit**: the transport part prepares the PDU, and FrIf fetches
the bytes shortly before the slot. An XCP-specific header in front of the packets tells the tool which ECU
sent them.

`Xcp_MainFunction` is a cyclic function for background work, such as ending a connection.

##### Standard and package side by side

| Question | Standard | Package |
|---|---|---|
| Supported buses | CAN, FlexRay, Ethernet (7.1 to 7.3) | The same three, and one part for a complex driver |
| Several packets in one frame | Must be possible on FlexRay (7.2) | Done by the FlexRay part |
| Hardware buffers on FlexRay | Reserved for XCP (7.2) | Separate PDUs for XCP |

#### 3. Worked Example

A tool records **30 signals of 4 bytes**. All numbers here are invented: a packet has at most 32 bytes, one
byte of packet number at the start of each packet, and a timestamp of 2 bytes in the first packet of a
sample.

**How many ODTs?**

- First ODT: 32 − 1 − 2 = 29 bytes → 7 signals.
- Next ODTs: 32 − 1 = 31 bytes → 7 signals each.
- 7 + 3 × 7 + 2 = 30 → **5 ODTs**.

One byte or three bytes stay free in the full packets, because a signal is not split. If the tool sorts
smaller signals into these gaps, it needs fewer packets.

**How large is the queue?** It shall hold two samples. Without any extra places it needs 2 × 5 × 32 =
**320 bytes**. The 30 addresses with 4 bytes each need only 120 bytes. So the packets dominate, as the
table above says.

**The same signals on classic CAN.** A packet has at most 8 bytes. After the packet number, 7 bytes are left,
so each packet carries one signal. The first one has 8 − 1 − 2 = 5 bytes, which is also one signal. The
sample needs **30 packets**, and each one is a frame.

| | 32-byte packets | CAN, 8-byte packets |
|---|---|---|
| Packets per sample | 5 | 30 |
| Useful bytes per packet, on average | 24 | 4 |

**Does it fit on the bus?** One frame with 8 bytes takes about 0.22 ms at 500 kbit/s (111 bits without stuff
bits). 30 frames take 30 × 0.222 = 6.7 ms.

| Event | Time on the bus | Bus load from XCP alone |
|---|---|---|
| every 10 ms | 6.7 ms | 67 % |
| every 100 ms | 6.7 ms | 6.7 % |

The recording at 10 ms would disturb the normal traffic of bus A. Three ways out: a slower event, fewer
signals, or a bus with longer frames.

#### 4. Elsewhere

A simple project often sends measured values in its own CAN frames, planned in the network description. That
needs no protocol. But every new signal needs a new build. With XCP, the tool chooses the signals at run
time, from the addresses in the description file of the ECU. The price is RAM for the queue and a protocol
module in the software.

**Related**
- [02 · FlexRay transport layer](02_flexray_transport_layer.md)
- [General · Measurement and Calibration](../../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)
- [Calibration and Measurement](../../15_Calibration-and-Measurement/README.md)
- [Package page · Communication Stack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
