---
id: flexray-n-01-cycle-static-and-dynamic-segments
title: Cycle, static and dynamic segments
kind: concept
packages: [NeoFrStack, NeoOs, NeoComPtc]
sources:
  spec:
    - { release: R19-11, document: SWS_FlexRayInterface, section: "4.1" }
    - { release: R19-11, document: SWS_FlexRayDriver, section: "8.4.16" }
  code:
    - { package: NeoFrStack, path: "NeoFrStack/Fr" }
    - { package: NeoFrStack, path: "NeoFrStack/FrIf" }
    - { package: NeoOs, path: "NeoOs/neo_FrOsSync" }
  ref:
    - { title: "FlexRay Communications System, Protocol Specification, Version 2.1 Revision A (2005)", section: "3.2.1, 4.2, 5.1, 7.2, 8.2, 8.3, 8.6, 8.8, 9.3.2.1.1, B.2, B.4.26" }
    - { title: "The Fully Networked Car, Geneva 2009: FlexRay presentation with the changes of version 3.0", url: "https://www.itu.int/dms_pub/itu-t/oth/06/1B/T061B00000200303PDFE.pdf" }
status: reviewed
---

# Cornell Notes

## Topic: Cycle, static and dynamic segments

### Cue Column
- Which question does a time-triggered bus answer that CAN leaves open?
- What are the four parts of a cycle, and which two can be missing?
- In which cycles is a frame with base cycle 3 and repetition 8 sent?
- Why can a long dynamic frame delay another one by a whole cycle?
- How do the nodes agree on the time without a master clock?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["Static segment<br/>fixed slots, same length"] --> D["Dynamic segment<br/>minislots, on demand"]
  D --> W["Symbol window<br/>optional"]
  W --> N["Network idle time<br/>clock correction"]
  N -.->|"next cycle, counter + 1"| S
  classDef data fill:#cfe8ff,color:#152f43
  classDef dyn fill:#ffe4b3,color:#443000
  classDef time fill:#e0e0e0,color:#222222
  class S data
  class D dyn
  class W,N time
```
*One communication cycle. All cycles have the same length and the same layout.*

On CAN, a frame waits until no higher priority wants the bus. How long this takes depends on the
other nodes. A steering or brake controller needs a stronger promise: this value arrives **at this time, in every cycle**. On FlexRay
all nodes share one clock and one plan, and a sender waits for its slot. This is called **time triggered**.

The bit rate is up to 10 Mbit/s on each of **two channels**, A and B. A frame can use both, so one broken
channel does no harm. Or each channel carries other frames, which gives more capacity.

##### The units of time

| Unit | Meaning |
|---|---|
| Microtick | Step of the own clock of one node. Other nodes may have another length |
| Macrotick (MT) | Common unit of the cluster. Each node builds it from a whole number of its microticks |
| Cycle | A fixed number of macroticks, equal in all nodes |
| Cycle counter | 0 to 63, then 0 again (version 3.0 also allows a lower end) |

##### Static segment and dynamic segment

| | Static segment | Dynamic segment |
|---|---|---|
| Built from | Static slots, all equally long | Minislots, short and equally long |
| A slot without a frame | Keeps its full length | Lasts only one minislot |
| Payload | Equal for all static frames | Each frame its own, up to 254 bytes |
| Promise | Fixed time in each cycle | Only an order: a lower number goes first |
| Fits for | Control signals | Diagnosis, calibration, rare events |

Each node counts the slots, separately for each channel. The slot number is the **frame ID**. In the static segment, the time of a slot is simply (ID − 1) × slot length.
In the dynamic segment the counter goes on. If the owner of a number has nothing to send, the next number follows after one
minislot. If it sends, the counter waits until the frame is over. So the time of a dynamic frame depends on the frames before it.

A sender must not run beyond the segment. Each node therefore has a **latest start** (`pLatestTx`), the last minislot in which it may
begin. It is calculated from the longest dynamic frame of this node.

The **symbol window** can carry a special test pattern. The **network idle time** (NIT) is silent. The nodes use it to
correct their clocks. The static segment and the NIT always exist.

##### Cycle multiplexing

Not every frame is needed in every cycle. A frame can have a **base cycle** B and a **repetition** R. It is sent in the cycles

B, B + R, B + 2R, … up to 63, with B smaller than R.

In version 2.1, R is 1, 2, 4, 8, 16, 32 or 64. These numbers divide 64, so the pattern stays regular when the counter
returns to 0. Several frames can share one slot in this way. In version 2.1 they must come from the same node if the slot is static. Version 3.0 lets different nodes share most static slots
and adds the repetitions 5, 10, 20, 40 and 50.

##### The frame

A frame has a header of 5 bytes, 0 to 254 bytes of payload and a CRC of 3 bytes. The header contains 5 single bits, the frame ID (11 bits), the payload length in 2-byte words (7),
a CRC of its own (11) and the cycle counter (6): 40 bits in total. Two of the single bits mark a **sync frame** and a
**startup frame**. Another one marks a **null frame**: the slot is used, but there is no valid data.

##### One clock without a master

Some nodes, 3 to 15 in version 2.1, send a sync frame in a static slot. Every node compares the planned and the real arrival time. It sorts the differences,
drops the extreme values and averages the largest and the smallest of the rest. One bad clock therefore cannot pull all others away.
Two corrections follow:

- **Offset correction** moves the start of the cycle. It is done in the NIT of odd cycles.
- **Rate correction** makes the own cycle a few microticks longer or shorter, so that the clocks drift less.

**Cold start.** Only the coldstart nodes may start the bus, normally three. The first one sends a
short symbol and then its startup frame in each cycle. Other coldstart nodes join from cycle 4 on. A normal node needs startup frames of at least two different nodes
before it takes part.

#### 2. In the Reference Package

`NeoFrStack` contains the driver `Fr`, the interface `FrIf`, the state manager `FrSM`, the network management `FrNm` and the transceiver `FrTrcv`. The software
fills and reads buffers at matching times, with the job list of `FrIf`. Long messages use `FrArTp` in `NeoComPtc`.
The folder `NeoOs/neo_FrOsSync` can couple the time of the operating system to the bus.

- [FlexRay stack in general](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/11_flexray_stack.md)
- [FlexRay stack in the reference package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/01_learning/02_flexray_stack.md)
- [FlexRay–OS synchronisation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/01_learning/03_flexray_os_synchronisation.md)
- [FlexRay transport layer](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/05_Transport-and-Measurement-Protocols/01_learning/02_flexray_transport_layer.md)

#### 3. Worked Example

All values are **invented**. One macrotick is 2 µs and the bit rate is 10 Mbit/s.

**Does the layout fill the cycle?** The cycle has 4,000 MT, that is 8 ms.

| Part | Calculation | MT |
|---|---|---:|
| Static segment | 70 slots × 50 MT | 3,500 |
| Dynamic segment | 40 minislots × 6 MT | 240 |
| Symbol window | | 60 |
| Network idle time | the rest | 200 |
| **Cycle** | | **4,000** |

A static slot lasts 100 µs. On the wire each byte needs 10 bits. With 64 bytes of payload, header and CRC, a frame has 720 bits, about 72 µs. The rest is a reserve for clock differences and the idle time.

**When is a multiplexed frame sent?** Slot 16, base cycle 3, repetition 8.

- Cycles: 3, 11, 19, 27, 35, 43, 51, 59. That is 64 ÷ 8 = 8 times in 64 cycles, every 8 × 8 ms = 64 ms.
- Time in the cycle: (16 − 1) × 50 = 750 MT, so 1.5 ms after the cycle start.
- Can a second frame use slot 16 with base 1 and repetition 2? No. It takes all odd cycles, also 3 and 11. Base 2 and repetition 8 is free.

**A long frame pushes another one.** The first dynamic slot is 71. Each frame belongs to another node. The lengths include one idle minislot at the end.

![Dynamic segment in two cycles: in cycle 10 the long frame 73 takes 20 minislots and frame 76 must wait, in cycle 11 frame 76 is sent](assets/01_cycle_static_and_dynamic_segments-long-frame-pushes.svg)
*Frame 76 comes too late in cycle 10, because frame 73 is long. The short frame 77 still fits.*

| Frame ID | Payload | Length | Latest start |
|---|---|---:|---|
| 71 | 8 bytes | 4 minislots | 40 − 4 + 1 = 37 |
| 73 | 200 bytes | 20 minislots | 40 − 20 + 1 = 21 |
| 76 | 160 bytes | 17 minislots | 40 − 17 + 1 = 24 |
| 77 | 8 bytes | 4 minislots | 37 |

In cycle 10 all four frames are ready:

1. Frame 71 uses the minislots 1 to 4. Number 72 is empty: minislot 5.
2. Frame 73 uses 6 to 25. The numbers 74 and 75 are empty: 26 and 27.
3. Number 76 comes at minislot 28. This is later than 24, so the node stays silent for one minislot.
4. Frame 77 starts at 29 and ends at 32. It has a higher number, but it is short enough.

In cycle 11 frame 73 has nothing to send. The numbers 72 to 75 use the minislots 5 to 8, and frame 76 uses 9 to 25. It is one
cycle late, about 8 ms. If frame 73 were sent in every cycle, frame 76 would never get its turn. Important data
belongs in the static segment.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| One dynamic frame is missing now and then | Long frames with lower IDs, latest start | The segment was already used up |
| The receiver gets null frames | Time at which the sender fills its buffer | The slot came, but no new data was ready |
| A single node never joins | Number of startup frames on the bus, cycle layout of the node | It needs two startup nodes and the same plan |

#### 4. Elsewhere

| | FlexRay | CAN |
|---|---|---|
| Access | Plan in time | Priority of the frame |
| Delay of a control signal | Known in advance | Depends on the load |
| A new frame | Needs a free slot in the common plan | Needs a free identifier |
| Lost frame | Not repeated | Repeated automatically |

FlexRay fits closed control loops over several ECUs. CAN fits when flexibility and price are more important.

**Related**
- [CAN](../../01_CAN/README.md)
- [LIN](../../02_LIN/README.md): also a time table, but one node leads
- [Other buses in the reference package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
