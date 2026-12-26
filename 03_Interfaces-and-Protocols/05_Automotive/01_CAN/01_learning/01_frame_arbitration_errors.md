---
id: can-n-01-frame-arbitration-errors
title: CAN frame, arbitration and errors
kind: concept
packages: [NeoCanStack, configuration_output]
sources:
  code:
    - { package: NeoCanStack, path: "NeoCanStack/neo_Can/neo_CanMcan_Src_c.xpt" }
    - { package: configuration_output, path: "_neoout/Can_PBcfg.c" }
  ref:
    - { title: "CAN Specification 2.0 (1991), Part B", section: "2, 3.2, 6, 7, 10" }
    - { title: "ISO 11898-1, Road vehicles: Controller area network, data link layer" }
    - { title: "ISO 11898-2, Road vehicles: Controller area network, high-speed physical medium attachment" }
status: reviewed
---

# Cornell Notes

## Topic: CAN frame, arbitration and errors

### Cue Column
- Why does a dominant bit always win on the wire?
- Which fields does a data frame have, and which of them are stuffed?
- How can two nodes start together and still lose no time?
- What does an acknowledge prove, and what not?
- How long is a frame with 8 bytes in the worst case?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["SOF<br/>1 bit"] --> B["Arbitration<br/>id and RTR"]
  B --> C["Control<br/>IDE, r0, DLC"]
  C --> D["Data<br/>0 to 8 bytes"]
  D --> E["CRC<br/>15 + 1 bits"]
  E --> F["ACK<br/>1 + 1 bits"]
  F --> G["EOF<br/>7 bits"]
  classDef who fill:#cfe8ff,color:#17324d
  classDef pay fill:#d9f2d9,color:#193c2c
  classDef chk fill:#ffe4b3,color:#4a3300
  class A,B,C who
  class D pay
  class E,F,G chk
```
*One data frame from left to right. Blue says what comes, green is the content, orange checks it.*

CAN connects many nodes with one pair of wires. There is no master. Every node may start when the bus is idle. So the protocol must answer two questions. Who may continue when two nodes start together? How do all nodes agree that a frame was good?

##### Two levels on two wires

The wires are CAN_H and CAN_L. The receiver looks only at the **difference** between them. A disturbance hits both wires almost equally, so the difference stays clean.

| Level | Bit | Typical CAN_H / CAN_L | Difference |
|---|---|---|---|
| **Dominant** | 0 | 3.5 V / 1.5 V | about 2 V |
| **Recessive** | 1 | 2.5 V / 2.5 V | about 0 V |

A dominant bit is driven. A recessive bit only means "nobody drives". So one dominant sender beats any number of recessive ones. Arbitration, acknowledge and error signalling all use this rule.

##### The data frame, field by field

| Field | Bits, 11-bit id | Meaning |
|---|---:|---|
| Start of frame (SOF) | 1 | Dominant. All nodes synchronise to this edge |
| Identifier | 11 | Names the content and sets the priority |
| RTR | 1 | Dominant in a data frame, recessive in a remote frame (a request for data) |
| IDE | 1 | Dominant: 11-bit id. Recessive: 29-bit id |
| r0 | 1 | Reserved, dominant |
| Data length code (DLC) | 4 | Number of data bytes |
| Data | 0 to 64 | Highest bit of each byte first |
| CRC and delimiter | 15 + 1 | Checksum, then one recessive bit |
| ACK slot and delimiter | 1 + 1 | Receivers answer in the slot |
| End of frame (EOF) | 7 | Recessive |

Before the next frame there are 3 more recessive bits, the **intermission**.

A frame with a **29-bit id** sends the first 11 id bits, two recessive bits (SRR and IDE), the other 18 id bits and then RTR. It has 20 more bits. If a frame with an 11-bit id has the same first 11 bits, it wins, because its RTR bit is dominant where the long frame sends SRR.

##### Bit stuffing

There is no clock wire. The receivers adjust their clock at the edges of the signal, and many equal bits have no edges. So the sender inserts one opposite bit after five equal bits, and the receivers remove it. This **stuffing** covers SOF to the last CRC bit, but not the CRC delimiter and what follows. Six equal bits in the stuffed part are always an error.

##### Arbitration without loss

Each sender reads back every bit. If it sends recessive and reads dominant, somebody with a **lower id** is sending. It stops at once, listens and tries again later. The frame of the winner is not damaged, and no time is lost.

![Three nodes send their identifiers bit by bit. The node with 0x3C0 stops at id bit 9, the node with 0x1A4 at id bit 7, and the bus carries 0x120](assets/01_frame_arbitration_errors-arbitration.svg)
*The bus always shows the dominant level. The lowest id stays until the end.*

This works only when all nodes see the same bit at the same time. The signal must reach the farthest node and come back before the bit is read. So a long bus needs a low bit rate. Two nodes must never send data frames with the same id: arbitration cannot separate them.

##### Bit timing in short

A bit is divided into small steps, the **time quanta**. The bus is read once per bit, at the **sample point**. An invented example: with 16 quanta per bit and 4 of them after the sample point, it lies at 12 / 16 = 75 %. All nodes need the same bit rate and nearly the same sample point. The calculation from a clock is in [CAN driver](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/01_learning/02_can_driver.md).

##### Acknowledge and errors

The sender leaves the ACK slot recessive. Every node that received the frame correctly sends a dominant bit there. So the ACK says "**at least one** node received it". It does not say which one, or that an application used the data.

| Error type | Found by | Rule that was broken |
|---|---|---|
| Bit error | The node that sends the bit | Level read is not the level sent. A lost arbitration and the ACK slot do not count |
| Stuff error | All | Six equal bits in the stuffed part |
| CRC error | Receiver | The calculated checksum differs |
| Form error | All | A fixed recessive bit is dominant |
| Acknowledge error | Sender | ACK slot stays recessive |

A healthy node that finds an error sends an **error flag** of six dominant bits. This breaks the stuffing rule or a fixed recessive bit, so all other nodes find an error too and send their own flags. Together this gives 6 to 12 dominant bits, then 8 recessive bits as delimiter. All nodes throw the frame away, and the sender repeats it automatically. So normally either every node has the frame or none. How often a node may do this is the subject of [note 03](03_bus_off_and_recovery.md).

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| One frame is repeated without end, with acknowledge errors | Is a second node awake? | Nobody can answer in the ACK slot |
| Every frame ends in an error as soon as one node joins | Bit rate of this node | It reads the bits at the wrong time |
| Errors only with a long cable or many nodes | Termination, sample point | Reflections, or the echo comes too late |
| High ids are late, no errors | Bus load | They lose arbitration again and again |

#### 2. In the Reference Package

The frame format is hardware work: the CAN controller stuffs, arbitrates, checks and repeats. The driver folder `NeoCanStack/neo_Can` holds a template for an M_CAN controller, and the generated `_neoout/Can_PBcfg.c` holds the bit timing. Received frames reach the software with id, length and data.

- [CAN package tour](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/01_learning/01_can_package_tour.md)
- [CAN interface](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/01_learning/03_can_interface.md): from id to PDU
- [General · CAN driver and transceiver](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/05_can_driver_and_transceiver.md)

#### 3. Worked Example

All ids, cycle times and bit rates are invented.

**Arbitration.** Three nodes start together.

| Id bit | 10 | 9 | 8 | 7 | 6 | 5 | 4 | 3 | 2 | 1 | 0 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0x120 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| 0x1A4 | 0 | 0 | 1 | **1** | – | – | – | – | – | – | – |
| 0x3C0 | 0 | **1** | – | – | – | – | – | – | – | – | – |
| Bus | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |

In the next round 0x1A4 wins against 0x3C0.

**Frame length**, 11-bit id, 8 data bytes:

1. Without stuffing: 1 + 11 + 1 + 1 + 1 + 4 + 64 + 15 + 1 + 1 + 1 + 7 = 108 bits. With intermission: **111 bits**.
2. The stuffed part has 34 + 64 = 98 bits. The first stuff bit needs five equal bits. It starts the next group itself, so every later one needs only four more. Worst case: (98 − 1) / 4, rounded down = **24 stuff bits**.
3. Longest frame: 111 + 24 = **135 bits**.

At 500 kbit/s one bit lasts 2 µs. With intermission the frame needs 222 µs to 270 µs. An example: id 0x3C0 with the data `00 00 5A 82 00 00 00 00` gets 13 stuff bits, so 124 bits or 248 µs.

**Bus load** in the worst case, 8 bytes in each frame:

| Messages | Cycle | Bits per second |
|---:|---:|---:|
| 10 | 10 ms | 10 × 135 × 100 = 135,000 |
| 10 | 20 ms | 10 × 135 × 50 = 67,500 |
| 20 | 100 ms | 20 × 135 × 10 = 27,000 |
| **Sum** | | **229,500** |

229,500 / 500,000 = **45.9 %**. Repeated frames after errors come on top.

#### 4. Elsewhere

LIN solves the access question differently. One commander asks for each frame by a fixed schedule, so two nodes normally never start together. That is cheap and predictable, but an urgent message waits for its slot. On CAN it waits only for the running frame and for lower ids.

**Related**
- [02 · CAN FD](02_can_fd.md)
- [03 · Bus-off and recovery](03_bus_off_and_recovery.md)
- [LIN](../../02_LIN/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
