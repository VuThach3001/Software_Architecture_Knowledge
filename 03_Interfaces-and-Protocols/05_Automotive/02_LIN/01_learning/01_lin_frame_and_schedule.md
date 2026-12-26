---
id: lin-n-01-lin-frame-and-schedule
title: LIN frame and schedule
kind: concept
packages: [NeoLinStack]
sources:
  spec:
    - { release: R19-11, document: SWS_LINInterface, section: "7.1.1, 7.2, 7.4.2" }
    - { release: R19-11, document: SWS_LINDriver, section: "8.2.2, 8.2.3" }
  code:
    - { package: NeoLinStack, path: "NeoLinStack/LinIf/LinIf_Mainfunction.c" }
    - { package: NeoLinStack, path: "NeoLinStack/Lin/Lin.c" }
    - { package: NeoLinStack, path: "NeoLinStack/LinSM" }
  ref:
    - { title: "LIN Specification Package, Revision 2.2A (2010)", section: "2.3, 2.4, 2.6, 2.8, 6.3" }
    - { title: "ISO 17987-3:2025, Road vehicles: Local Interconnect Network (LIN), Part 3: Protocol specification" }
status: reviewed
---

# Cornell Notes

## Topic: LIN frame and schedule

### Cue Column
- Who may start a frame, and who sends the data?
- Why does every frame begin with a break and the byte 0x55?
- How do you calculate the protected identifier and the checksum by hand?
- Why is a slot longer than the frame in it?
- How does the bus go to sleep and wake up again?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant C as Commander
  participant A as Responder A
  participant B as Responder B
  Note over C: Slot 1 of the schedule table
  C->>A: Header with identifier 1
  C->>B: The same header
  A-->>C: Response, A publishes this frame
  Note over C: Slot 2
  C->>A: Header with identifier 2
  C->>B: The same header
  C-->>B: Response, the commander publishes this frame
```
*Every header comes from the commander. The identifier decides which node sends the response. All nodes hear everything.*

A window switch or a small fan motor needs few data and must be cheap. LIN (Local Interconnect Network) uses
**one signal wire**, 1 to 20 kbit/s, and a simple serial interface. A resistor pulls the wire
high. Each node can pull it low. Low is called **dominant** (bit 0), high is **recessive** (bit 1).

One node, the **commander**, decides who talks. The others are **responders**. The node that sends the data of a frame is its **publisher**. LIN 2.2A and AUTOSAR R19-11
use the older words master and slave. ISO 17987:2025 uses commander and responder.

##### The frame on the wire

![A LIN frame as a wave: break, sync byte 0x55, protected identifier 0xA3, four data bytes and checksum 0x66](assets/01_lin_frame_and_schedule-frame-on-the-wire.svg)
*The frame of the worked example. The commander sends the header, and one responder sends the rest.*

| Part | Bits | Sent by | Purpose |
|---|---:|---|---|
| Break | at least 13 low, 1 high | Commander | Marks the start of a frame |
| Sync byte 0x55 | 10 | Commander | Shows the bit time |
| Protected identifier | 10 | Commander | Names the frame |
| 1 to 8 data bytes | 10 each | Publisher | The content |
| Checksum | 10 | Publisher | Finds transmission errors |

A byte on the wire has 10 bits: a start bit (0), eight data bits with the **lowest bit first**, and a stop bit (1).

**Why a break?** In a normal byte, at most nine bits in a row are low: the start bit and eight zeros. So 13 low bits
cannot be data. Each node finds the start again, even after an error.

**Why 0x55?** With start and stop bit, 0x55 gives 0-1-0-1-0-1-0-1-0-1. That is five falling edges, and 8 bit times lie between the
first and the fifth. A responder without a precise clock may be up to 14 % wrong. It measures this distance, divides by 8 and
knows the bit time of the commander.

##### Protected identifier

The identifier has 6 bits (0 to 63). Two parity bits protect it, because a wrong identifier would give the data
a wrong meaning. ⊕ is exclusive OR:

- Bit 6: P0 = ID0 ⊕ ID1 ⊕ ID2 ⊕ ID4
- Bit 7: P1 = NOT (ID1 ⊕ ID3 ⊕ ID4 ⊕ ID5)

##### Checksum

Add the bytes. Each time the sum is greater than 255, subtract 255. At the end, invert all bits.

- **Classic**: only the data bytes. For LIN 1.x responders and always for the identifiers 0x3C and 0x3D.
- **Enhanced**: the protected identifier and the data bytes. For LIN 2.x responders.

##### Frame types

| Type | What happens in the slot |
|---|---|
| Unconditional (0x00 to 0x3B) | The header is always sent, and the one publisher always answers. |
| Event-triggered | Several responders share one header. Only a node with new data answers. The first data byte holds the protected identifier of its own frame. If two answer, they collide. The commander then runs a short collision table that asks each one with its own header. |
| Sporadic | Several frames of the commander share one slot. It sends the most important one with new data, or stays silent. |
| Diagnostic | 0x3C is the master request, 0x3D the slave response. Always 8 data bytes. They carry the transport layer. |

The identifiers 0x3E and 0x3F are reserved.

##### Schedule table and slot

The commander works through a **schedule table**: a list of frames, each with a slot time. Two nodes therefore never start by accident at
the same time, and the bus load is known in advance. The price: a responder with news must wait for its header.

A slot is a multiple of the **time base** of the commander, usually 5 or 10 ms. The specification allows pauses between the bytes, up to
40 % of the nominal time. So plan with the longest frame:

- Nominal frame = 34 bits + 10 × (data bytes + 1) bits
- Longest frame = 1.4 × nominal frame
- Slot > jitter + longest frame. The **jitter** is the variation of the start of the header.

##### Sleep and wake-up

The commander sends the **go-to-sleep command**: identifier 0x3C, first data byte 0x00, all others 0xFF. A responder also
goes to sleep by itself after 4 to 10 s without any edge on the bus.

Each node may wake the bus. It pulls the wire low for 250 µs to 5 ms. The responders must be ready within 100 ms, and then the commander sends headers. If no
header follows, the node repeats the signal after 150 to 250 ms. After three attempts it waits at least 1.5 s.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| No headers at all | Schedule and sleep state of the commander | Only the commander starts frames |
| Header, but never a response | Supply and identifier list of the responder | It is off, or it does not know this identifier |
| Checksum wrong in every frame of one node, data plausible | Classic or enhanced | The two sides calculate differently |
| One signal is old | The running schedule table | The frame has no slot in it, or it comes rarely |
| Wire always low | Short circuit to ground, or one node that blocks | One low node wins against all others |

#### 2. In the Reference Package

`NeoLinStack` holds the modules in own folders: `Lin` (driver), `LinIf` (interface with the schedule tables), `LinSM` (state manager) and `LinTrcv`
(transceiver). The transport layer for the diagnostic frames is part of `LinIf`. The identifiers, the checksum model of each frame and the schedule are
generated configuration. For each slot, `LinIf` gives the driver the protected identifier, with the parity bits already in it, and the checksum model.

- [LIN stack in general](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/10_lin_stack.md): calls between the modules, and how a table is changed.
- [LIN stack in the reference package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/01_learning/01_lin_stack.md): who asks for the diagnostic tables.

#### 3. Worked Example

All values are **invented**: identifier 0x23, data `6E 90 05 F1`, enhanced checksum, 10 kbit/s, time base 5 ms, jitter 0.2 ms.

**Protected identifier.** 0x23 = 10 0011 in binary, so ID0 = 1, ID1 = 1, ID2 = 0, ID3 = 0, ID4 = 0, ID5 = 1.

- P0 = 1 ⊕ 1 ⊕ 0 ⊕ 0 = 0
- P1 = NOT (1 ⊕ 0 ⊕ 0 ⊕ 1) = NOT 0 = 1
- Bits 7 to 0: 1 0 10 0011 = **0xA3**

**Checksum.** Start with the protected identifier.

| Add | Sum | After "minus 255" |
|---|---|---|
| 0xA3 | 0xA3 | 0xA3 |
| 0x6E | 0x111 | 0x12 |
| 0x90 | 0xA2 | 0xA2 |
| 0x05 | 0xA7 | 0xA7 |
| 0xF1 | 0x198 | 0x99 |

Inverted: 0xFF − 0x99 = **0x66**. The receiver adds all bytes in the same way, also the checksum, and must get 0xFF: 0x99 + 0x66 = 0xFF.

The classic checksum over the four data bytes would be 0x0A. A receiver with the wrong setting rejects each frame,
although all bits arrived correctly.

**Time.** One bit lasts 1 ÷ 10,000 s = 0.1 ms.

- Nominal: 34 + 10 × (4 + 1) = 84 bits = 8.4 ms
- Longest: 1.4 × 84 = 117.6 bits = 11.76 ms
- With jitter: 11.96 ms. The next multiple of 5 ms is **15 ms**.

A slot of 10 ms would fit the nominal frame, but not the longest one.

**Table.** Add a frame with 8 data bytes and one with 7. The same calculation gives 17.56 ms and 16.16 ms, so two slots of 20 ms. One
round lasts 15 + 20 + 20 = 55 ms. A switch pressed just after its frame waits almost 55 ms for the next header.

#### 4. Elsewhere

| | LIN | Classic CAN |
|---|---|---|
| Wires | 1 | 2 |
| Bit rate | up to 20 kbit/s | up to 1 Mbit/s |
| Who starts a frame | Only the commander | Any node, the priority decides |
| Urgent news | Waits for its slot | Waits only for the running frame and higher priorities |
| Error | No automatic repetition | Automatic repetition |

LIN fits when a value may be some ten milliseconds old and the price counts. If the commander fails, the whole bus is silent.

**Related**
- [CAN](../../01_CAN/README.md)
- [FlexRay](../../04_FlexRay/README.md): a time table without a commander
- [Communication Stack](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
