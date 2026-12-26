---
id: can-n-02-can-fd
title: CAN FD
kind: concept
packages: [NeoCanStack, NeoComPtc, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANDriver, section: "7.12, 8.2.3" }
    - { release: R19-11, document: SWS_CANTransportLayer, section: "7.3.8" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/neo_Can/neo_CanMcan_Src_c.xpt" }
    - { package: configuration_output, path: "_neoout/CanTp_Cfg.h" }
  ref:
    - { title: "ISO 11898-1:2015, Road vehicles: Controller area network, data link layer" }
    - { title: "CAN in Automation, CAN FD: the basic idea", url: "https://can-cia.org/can-knowledge/can-fd-the-basic-idea" }
    - { title: "CAN in Automation, Cyclic redundancy check in CAN frames", url: "https://can-cia.org/can-knowledge/cyclic-redundancy-check-crc-in-can-frames" }
    - { title: "Linux kernel documentation, SocketCAN", section: "Transmitter Delay Compensation", url: "https://docs.kernel.org/networking/can.html" }
status: reviewed
---

# Cornell Notes

## Topic: CAN FD

### Cue Column
- Why can the data part be fast, but not the arbitration?
- What do FDF, BRS and ESI say?
- Which length do you send for 50 bytes?
- Why does CAN FD count its stuff bits?
- What does a classic node do with a CAN FD frame?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Slow phase<br/>SOF, id, FDF"] -->|"BRS bit"| B["Fast phase<br/>ESI, DLC, data, CRC"]
  B -->|"CRC delimiter"| C["Slow phase<br/>ACK, EOF"]
  classDef slow fill:#cfe8ff,color:#17324d
  classDef fast fill:#ffe4b3,color:#4a3300
  class A,C slow
  class B fast
```
*Only the middle of the frame is fast. There, exactly one node is sending.*

##### Why FD?

A classic frame with 8 bytes has 111 bits, but only 64 of them are data ([note 01](01_frame_arbitration_errors.md)). And the bit rate cannot simply be raised: during arbitration and acknowledge several nodes send at the same time, so the signal must travel to the farthest node and back within one bit.

Between these two phases only **one** node sends. The echo does not matter there. CAN FD (flexible data rate) uses this in two ways:

1. **More data:** up to 64 bytes per frame.
2. **A second bit rate** for the middle of the frame.

##### Three new bits

| Bit | Recessive (1) | Dominant (0) |
|---|---|---|
| **FDF**, FD format | CAN FD frame | Classic frame |
| **BRS**, bit rate switch | Switch to the fast bit rate | Keep the slow bit rate |
| **ESI**, error state indicator | Sender is error passive | Sender is error active |

The switch happens at the sample point of BRS. The way back is at the sample point of the CRC delimiter. ESI shows all nodes that a sender has trouble; the states are explained in [note 03](03_bus_off_and_recovery.md). CAN FD has no remote frames. The place of RTR is always dominant and is called RRS.

##### From DLC to length

The DLC still has 4 bits. The codes 0 to 8 mean the same as before. The codes 9 to 15 jump:

| DLC | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Bytes | 12 | 16 | 20 | 24 | 32 | 48 | 64 |

There is no frame with 50 bytes. The sender takes the next larger length, 64, and fills 14 bytes with a **padding** value. The real length must be known from the configuration or from the transport protocol.

##### A stronger check

A longer frame needs a longer checksum:

| Data | Checksum | Fixed stuff bits |
|---|---|---:|
| 0 to 16 bytes | CRC-17 | 6 |
| 20 to 64 bytes | CRC-21 | 7 |

Classic CAN has a weak point. A bit error can create or remove a stuff bit. Then the receiver works with a shifted bit stream, and the CRC finds fewer errors than expected. ISO CAN FD closes this gap:

- **Stuff count.** The sender counts the normal stuff bits and sends the count modulo 8, as 3 Gray-coded bits and a parity bit. The receiver compares it with its own count.
- **Fixed stuff bits.** The normal stuffing (after five equal bits) ends with the last data bit. In the CRC field, stuff bits stand at fixed positions: one before the stuff count, then one after every 4 bits. Each is the opposite of the bit before it. Their positions do not depend on the data.

The first controllers, before the ISO standard, had no stuff count. They are called "non-ISO CAN FD" and do not understand ISO frames.

##### Transmitter delay compensation

A sender reads back each bit to find bit errors. The bit goes out through the transceiver and comes back after the **loop delay**. In the slow phase this delay is small compared with the bit. In the fast phase it can be longer than the time to the sample point. Then the sender reads the *previous* bit and reports an error that does not exist.

The remedy: the sender measures the loop delay in every frame, at the edge from FDF to the next bit, which is always dominant. In the fast phase it checks its bits later, at a **secondary sample point** = measured delay + a configured offset. An invented example: 5 Mbit/s, so 200 ns per bit, sample point at 150 ns, loop delay 180 ns. At 150 ns the own bit has not come back yet. With an offset of 150 ns the check happens after 330 ns, inside the right bit, which is on the wire from 180 ns to 380 ns.

##### Classic and FD nodes on one bus

| Situation | Result |
|---|---|
| FD node receives a classic frame | Works. Every FD controller also knows the classic format |
| Classic node receives an FD frame | It reads the bits after FDF in the wrong way, finds an error and **destroys the frame** with an error flag |
| Classic node that tolerates FD | It sees the recessive FDF, stops reading and waits quietly for the end |

So one old node is enough to stop all FD traffic. Common solutions are to send only classic frames on this bus, to keep the old nodes silent while FD frames are sent, or to put a gateway between two buses.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| Classic frames work, every FD frame ends in an error | Is a classic node on the bus? | It destroys FD frames |
| FD works without BRS, fails with BRS | Fast bit timing, delay compensation | The fast phase is read at the wrong time |
| FD frames fail between two certain controllers only | ISO or non-ISO mode | Different CRC field |

#### 2. In the Reference Package

- `NeoCanStack/neo_Can` holds the driver template. In AUTOSAR the second bit rate is an optional part of the controller configuration, and the two highest bits of the CAN id type tell classic from FD and 11-bit from 29-bit ids (SWS_CANDriver 7.12, 8.2.3).
- `_neoout/CanTp_Cfg.h` holds the switch for CAN FD support of the transport layer. See [CAN transport layer](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/05_Transport-and-Measurement-Protocols/01_learning/01_can_transport_layer.md).
- How the driver shares its message RAM: [CAN driver](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/01_learning/02_can_driver.md). An element with 64 data bytes needs more RAM than one with 8.

#### 3. Worked Example

**How long do 64 bytes take?** The bit rates are invented: 500 kbit/s slow (2 µs per bit) and 2 Mbit/s fast (0.5 µs per bit). 11-bit id, normal stuff bits not counted.

| Phase | Fields | Bits |
|---|---|---:|
| Slow | SOF 1, id 11, RRS 1, IDE 1, FDF 1, reserved 1, BRS 1 | 17 |
| Fast | ESI 1, DLC 4, data 512, stuff count 4, CRC 21, fixed stuff bits 7, CRC delimiter 1 | 550 |
| Slow | ACK 1 + 1, EOF 7, intermission 3 | 12 |

BRS and the CRC delimiter are split between the two rates. Here each counts as a whole bit, which is a very small error.

- Slow: 17 + 12 = 29 bits × 2 µs = 58 µs
- Fast: 550 bits × 0.5 µs = 275 µs
- Together: **333 µs**

Eight classic frames with 8 bytes: 8 × 111 bits × 2 µs = **1,776 µs**.

| Way to send 64 bytes | Time | Compared with classic |
|---|---:|---:|
| 8 classic frames, 500 kbit/s | 1,776 µs | 100 % |
| 1 FD frame without BRS, 579 bits at 500 kbit/s | 1,158 µs | 65 % |
| 1 FD frame, 500 kbit/s and 2 Mbit/s | 333 µs | 19 % |
| 1 FD frame, 500 kbit/s and 5 Mbit/s | 168 µs | 9 % |

Three lessons:

1. The long frame alone saves a third, without any faster bit.
2. Four times the bit rate does not give a quarter of the time. The 58 µs of the slow phase stay.
3. For small messages the gain is small. An FD frame with 8 bytes needs 58 + 97 × 0.5 = 106.5 µs, against 222 µs.

#### 4. Elsewhere

**CAN XL** continues the idea. A frame carries up to 2,048 bytes, and the arbitration works as before. It aims at the gap between CAN FD and Ethernet. For short control messages CAN FD is enough. FlexRay, an older answer to the same need, uses a fixed time schedule instead of priorities.

**Related**
- [01 · CAN frame, arbitration and errors](01_frame_arbitration_errors.md)
- [05 · Transport protocol ISO 15765-2](05_transport_protocol_iso_15765.md)
- [FlexRay](../../04_FlexRay/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
