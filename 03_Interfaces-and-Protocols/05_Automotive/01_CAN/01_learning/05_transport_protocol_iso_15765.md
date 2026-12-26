---
id: can-n-05-transport-protocol-iso-15765
title: Transport protocol ISO 15765-2
kind: concept
packages: [NeoComPtc, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANTransportLayer, section: "7.3.1, 7.3.2, 7.3.8" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/CanTp/CanTp.c" }
    - { package: configuration_output, path: "_neoout/CanTp_Cfg.c" }
  ref:
    - { title: "ISO 15765-2, Road vehicles: Diagnostic communication over Controller Area Network, Part 2: Transport protocol and network layer services" }
    - { title: "Python package for UDS, knowledge base: Diagnostics over CAN", url: "https://uds.readthedocs.io/en/latest/pages/knowledge_base/can.html" }
    - { title: "Linux kernel documentation, ISO 15765-2 (ISO-TP)", url: "https://docs.kernel.org/networking/iso15765-2.html" }
status: reviewed
---

# Cornell Notes

## Topic: Transport protocol ISO 15765-2

### Cue Column
- How does the first half byte tell you the kind of frame?
- Who decides the speed of the transfer?
- Which number comes after sequence number 15?
- Which side runs N_Bs, and which side runs N_Cr?
- What changes for messages over 4,095 bytes, and for CAN FD?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant E as ECU, 0x7A8
  participant T as Tester, 0x7A0
  E->>T: First frame, length 20, 6 bytes
  T->>E: Flow control, go on, 10 ms pause
  E->>T: Consecutive frame 1, 7 bytes
  Note over E,T: pause of at least 10 ms
  E->>T: Consecutive frame 2, 7 bytes
```
*A long answer in three data frames. The receiver sends one frame back, to say how fast it can read.*

A classic CAN frame holds 8 bytes. A diagnostic answer can have hundreds. ISO 15765-2, often called **ISO-TP**, cuts a message into frames and joins them again. The receiver controls the speed, because it knows its own buffer.

Each frame starts with a few bytes of **protocol control information** (PCI). The first half byte is the frame type.

##### Four frame types

| Type | First bytes | Message bytes in 8 |
|---|---|---:|
| **Single frame** (SF) | `0L`: L = length 1 to 7 | up to 7 |
| **First frame** (FF) | `1L LL`: 12-bit length, up to 4,095 | 6 |
| **Consecutive frame** (CF) | `2N`: N = sequence number | up to 7 |
| **Flow control** (FC) | `3S BB TT`: status, block size, separation time | 0 |

**Sequence number.** The first CF has number 1. After 15 (`2F`) comes 0 (`20`), then 1 again. The number does not say which part this is. It only shows that no frame was lost. If a wrong number arrives, the receiver stops, and the whole message must be sent again. ISO-TP itself repeats nothing.

##### Flow control

| Field | Value | Meaning |
|---|---|---|
| Status S | 0 | Continue |
| | 1 | Wait, another FC will come |
| | 2 | Overflow: the message is too long for me, stop |
| Block size (BS) | 0 | Send all the rest without another FC |
| | 1 to 255 | After this number of CFs wait for the next FC |
| Separation time (STmin) | `00` to `7F` | 0 to 127 ms |
| | `F1` to `F9` | 100 to 900 µs |
| | others | Reserved. The sender then uses 127 ms |

STmin is the pause from the **end** of one CF to the start of the next. It is a minimum. The sender may be slower.

> [!TIP]
> `0A` is 10 ms, but `F5` is 500 µs and not 245 ms. If a transfer is much slower than planned, look at this byte first.

##### Timeouts

A lost frame must not block both sides for ever. ISO 15765-2 gives 1,000 ms for each of these:

| Timer | Runs in | Waits for |
|---|---|---|
| `N_As` | Sender | Own frame is really on the bus |
| `N_Bs` | Sender | Flow control of the receiver |
| `N_Cr` | Receiver | Next consecutive frame |

A simple rule: the letter in the middle is the phase, the small letter is the side (`s` sender, `r` receiver). The receiver has the same limit for sending its own flow control, `N_Ar`. When a timer ends, this side gives up, and the message is lost as a whole.

##### Addressing and padding

- **Normal addressing:** the CAN id alone names sender and receiver. The PCI is in byte 0.
- **Extended addressing:** byte 0 holds the target address, and the PCI moves to byte 1. Every frame carries one message byte less: SF 6, FF 5, CF 6.
- A request to all ECUs at once (**functional** request) must fit into a single frame. Many receivers cannot send one flow control.

The last frame is often not full. With **padding** the sender fills it to 8 bytes with a fixed value. The receiver knows the real length from the SF or the FF and ignores the rest. Emission diagnosis always uses 8 bytes; for other diagnosis the project decides (SWS_CANTransportLayer 7.3.8).

##### With CAN FD

| Frame | Classic form | Additional form |
|---|---|---|
| SF | `0L`, up to 7 bytes | `00 LL`, up to 62 bytes, in frames longer than 8 bytes |
| FF | `1L LL`, up to 4,095 bytes | `10 00` and a 4-byte length, for longer messages |
| CF | 7 bytes | up to 63 bytes |

A length of 0 cannot be right in the classic form, so it works as an **escape**: "the real length follows". The long FF was added in the 2016 edition. It is also allowed in classic frames, where only 2 bytes remain for the message. For lengths above 8, padding is a must, because CAN FD knows only certain frame lengths ([note 02](02_can_fd.md)).

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| Only the first frame, then nothing for 1 s | FC on the other id | `N_Bs` ends: FC missing or with the wrong id |
| Stops after some CFs | Block size, next FC | The sender waits for a new FC |
| Receiver stops, all frames are in the trace | Sequence numbers | A number is missing or doubled |
| Short messages work, long ones fail at once | FC status 2 | Buffer of the receiver is too small |

#### 2. In the Reference Package

`NeoComPtc/CanTp` holds the module, and `_neoout/CanTp_Cfg.c` holds the connections with their block size, separation time and timers.

- [General · CAN transport layer](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/08_can_transport_layer.md): the calls between CanTp and PduR
- [CAN transport layer](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/05_Transport-and-Measurement-Protocols/01_learning/01_can_transport_layer.md): channels, buffers, tasks, and the time of a 200-byte request
- [Tester values and routines](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/19_Mechanisms-in-Practice/01_learning/11_tester_values_and_routines.md): what the bytes of an answer mean

#### 3. Worked Example

All ids, data and times are invented. A tester asks for two values with one request, `22 2A 10 2A 11`. The answer has 20 bytes.

| Id | Frame | Decoded |
|---|---|---|
| 0x7A0 | `05 22 2A 10 2A 11 CC CC` | SF, 5 bytes, then 2 bytes of padding |
| 0x7A8 | `10 14 62 2A 10 09 C4 2A` | FF, length 0x014 = 20, the first 6 bytes |
| 0x7A0 | `30 00 0A CC CC CC CC CC` | FC: continue, BS 0, STmin 10 ms |
| 0x7A8 | `21 11 44 45 4D 4F 2D 46` | CF number 1, 7 bytes, together 13 |
| 0x7A8 | `22 41 4E 2D 30 30 34 32` | CF number 2, 7 bytes, together 20: complete |

**Join the bytes** without the PCI: `62 2A 10 09 C4 2A 11 44 45 4D 4F 2D 46 41 4E 2D 30 30 34 32`

| Bytes | Meaning |
|---|---|
| `62` | Positive answer to service 0x22 (0x22 + 0x40) |
| `2A 10` | First data identifier, fan speed |
| `09 C4` | 2,500 × 0.5 rpm = 1,250 rpm |
| `2A 11` | Second data identifier, a text. It is cut: `2A` is in the FF, `11` in the first CF |
| `44 45 … 32` | 13 characters: "DEMO-FAN-0042" |

A decoder that looks at single frames would miss `2A 11`. Always join first, then decode.

**Transfer time** from the start of the FF to the end of the last CF. Each frame takes at most 270 µs at 500 kbit/s ([note 01](01_frame_arbitration_errors.md)). Each side needs 0.5 ms to react.

| Part | Calculation | Time |
|---|---|---:|
| Frames | 4 × 0.27 ms (FF, FC, 2 CF) | 1.08 ms |
| Reaction of the tester before the FC | | 0.50 ms |
| Reaction of the ECU before the first CF | | 0.50 ms |
| Pause between the two CFs | 1 × STmin | 10.00 ms |
| **Sum** | | **12.08 ms** |

With STmin 0 only the reaction time of 0.5 ms remains between the CFs: 1.08 + 3 × 0.5 = **2.58 ms**. The pause, not the bit rate, decides.

**Two variants:**

- Extended addressing: 5 + 6 + 6 + 3 bytes. This needs 3 CFs and 2 pauses.
- CAN FD: the PCI `00 14` and 20 bytes are 22 bytes. The next length is 24. **One** frame is enough, without FC and without a pause.

#### 4. Elsewhere

**Diagnostics over IP** uses TCP. TCP also cuts, joins and controls the speed, but it repeats lost parts by itself, and every byte is counted. ISO-TP is much smaller. It can be simple because the CAN controller already repeats bad frames.

**Related**
- [02 · CAN FD](02_can_fd.md)
- [UDS and OBD](../../07_UDS-and-OBD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
