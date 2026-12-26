---
id: sent-n-01-sent-frame-and-nibbles
title: SENT frame and nibbles
kind: concept
packages: [NeoSentStack, NeoDELib]
sources:
  code:
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentDrv" }
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentIf" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensDd" }
  ref:
    - { title: "SAE J2716, SENT: Single Edge Nibble Transmission for Automotive Applications (editions 2010 and 2016)" }
    - { title: "Microchip online documentation: SENT module, architectural overview", url: "https://onlinedocs.microchip.com/oxy/GUID-04B5982F-17EC-4A6E-B7FE-72DF0A5463B9-en-US-3/GUID-79285F85-F266-4CB4-95E2-A8EE7485EACC.html" }
    - { title: "Wikipedia: SENT (protocol)", url: "https://en.wikipedia.org/wiki/SENT_(protocol)" }
status: reviewed
---

# Cornell Notes

## Topic: SENT frame and nibbles

### Cue Column
- Why does SENT put the number into a time and not into a voltage?
- How does the receiver learn the tick of a sensor with a cheap clock?
- Which nibbles does the CRC protect?
- How does one frame carry two values, and a third one very slowly?
- How do you decode a frame from its pulse lengths?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  E["Falling edges<br/>measure each pulse"] --> C["Calibration pulse<br/>÷ 56 = tick"]
  C --> N["Other pulses<br/>÷ tick − 12 = nibble"]
  N --> K{"CRC<br/>right?"}
  K -->|yes| V["Raw value<br/>→ physical value"]
  K -->|no| X["Discard the frame"]
  classDef time fill:#e0e0e0,color:#222222
  classDef data fill:#cfe8ff,color:#152f43
  classDef check fill:#ffe4b3,color:#443000
  class E,C time
  class N,V data
  class K,X check
```
*The way of the receiver from edges to a value. The worked example follows these steps.*

An analog sensor sends a voltage. Noise, a bad ground or a dirty contact changes it, and the ECU cannot see
that the value is wrong. A bus such as CAN or LIN solves this, but the sensor then needs a bus interface. SENT (Single Edge Nibble Transmission, SAE J2716) lies between the two: digital, with a check number, but only **one signal
wire** and only **one direction**, from the sensor to the ECU. With supply and ground this makes three wires.

##### Tick and pulse

The number is in the **time between two falling edges**. Only this kind of edge counts, so different rise and fall times of the signal do not matter.
The unit is the **tick**. The sensor maker chooses it, from 3 to 90 µs.

A group of 4 bits is a **nibble**, with a value from 0 to 15. Its pulse is **12 + value** ticks long: 12 to 27 ticks. The line is low for more than 4 ticks, usually 5, at the
beginning of each pulse. The minimum of 12 ticks leaves room for this low phase and for a high phase.

##### The frame

![SENT frame of the worked example as a pulse train: calibration 56 ticks, status 8, data 5 B 4 B 4 A, CRC 9 and a pause pulse](assets/01_sent_frame_and_nibbles-pulse-train.svg)
*The frame of the worked example. Each pulse starts with a falling edge. A longer pulse means a larger number.*

| Pulse | Ticks | Content |
|---|---:|---|
| Calibration | 56 | Always the same length. Start of the frame and measure for the tick |
| Status nibble | 12 to 27 | Bits 0 and 1: free for the sensor, for example an error sign. Bits 2 and 3: slow channel |
| 1 to 6 data nibbles | 12 to 27 each | The measured values. The number of nibbles is fixed for a sensor |
| CRC nibble | 12 to 27 | Check number over the data nibbles |
| Pause (optional) | 12 to 768 | Makes all frames equally long |

Without a pause pulse, the length of the frame depends on the values. With six data nibbles it is 56 + 8 × 12 = 152 ticks
at least and 56 + 8 × 27 = 272 ticks at most. A fixed length is easier for a control loop, because the values then arrive at equal distances.

##### Limits for the clock

The sensor may have a cheap clock with an error of up to **±20 %**. The receiver measures the calibration pulse
and calculates the real tick. Two checks belong to it:

1. Is the calibration pulse within ±20 % of the nominal length? No nibble can be confused with it. Even with a slow clock a nibble lasts only 27 × 1.2 = 32.4 nominal ticks, and a
   calibration pulse with a fast clock lasts 56 × 0.8 = 44.8.
2. Does it differ from the calibration pulse before by more than 1/64 (1.56 %)? A clock drifts slowly. A jump is a sign of a disturbed edge.

Why such a small limit? The longest nibble has 27 ticks. An error of 1/64 is 27 ÷ 64 = 0.42 ticks there. This is just below half a tick, where rounding would give the next number.

##### Two channels in one frame

Six nibbles have 24 bits. A common format cuts them into **two values of 12 bits**. This is the **fast channel** data. In several formats the second value comes with its
low nibble first. Some sensors send the same quantity twice, the second time inverted (4095 − value). The ECU can
then compare both.

##### The slow channel

Temperature, a part number or an error code change slowly. They travel in bits 2 and 3 of the status nibble, a few bits per frame.

| | Short format | Enhanced format |
|---|---|---|
| Frames for one message | 16 | 18 |
| Bit 3 | 1 in the first frame, then 0 | Start pattern and a part of the content |
| Bit 2 | One message bit per frame | CRC and data bits |
| Message | 4-bit ID, 8-bit data, 4-bit CRC | 8-bit ID with 12-bit data, or 4-bit ID with 16-bit data, 6-bit CRC |

If one frame is lost, the whole slow message is lost.

##### CRC-4

The polynomial is x⁴ + x³ + x² + 1 and the start value (seed) is 5 (0101 in binary). The table makes it easy by hand. For each data nibble:

new = nibble ⊕ table[old]

| Old | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | A | B | C | D | E | F |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Table | 0 | D | 7 | A | E | 3 | 9 | 4 | 1 | C | 6 | B | F | 2 | 8 | 5 |

⊕ is exclusive OR. Since the edition of 2010 the recommended method ends with one more step, as if a nibble 0 followed: CRC = table[old]. The older method stops
before it. The status nibble is **not** protected.

#### 2. In the Reference Package

AUTOSAR R19-11 has no SENT module, so `NeoSentStack` is a complex driver. `neo_SentDrv` serves the receiver hardware and takes complete frames. `neo_SentIf` splits
them into channels and handles the slow messages. The device library `NeoDELib` turns the raw number into a physical value.

- [SENT stack](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/01_learning/04_sent_stack.md): interrupts, callbacks and the way to the application.
- [A SENT sensor from the data sheet](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/19_Mechanisms-in-Practice/01_learning/07_sent_sensor_from_the_data_sheet.md): which line of the data sheet becomes which setting, and a table to find faults.

#### 3. Worked Example

An **invented** position sensor has a nominal tick of 5 µs. Channel 1 is the position: raw 200 = 0 %, raw 3800 = 100 %. Channel 2 is 4095 − channel 1, low nibble first. An oscilloscope
shows these times between the falling edges, in µs:

`268.8  96.0  81.6  110.4  76.8  110.4  76.8  105.6  100.8  508.8`

**Step 1: tick.** 268.8 ÷ 56 = **4.8 µs**. The sensor is 4 % fast. That is allowed: the limits are 224 µs and 336 µs (280 µs ± 20 %).

**Step 2: nibbles.** Divide by 4.8 and subtract 12.

| Pulse | Time | Ticks | Value |
|---|---:|---:|---|
| Status | 96.0 µs | 20 | 8 |
| Data 1 | 81.6 µs | 17 | 5 |
| Data 2 | 110.4 µs | 23 | B |
| Data 3 | 76.8 µs | 16 | 4 |
| Data 4 | 110.4 µs | 23 | B |
| Data 5 | 76.8 µs | 16 | 4 |
| Data 6 | 105.6 µs | 22 | A |
| CRC | 100.8 µs | 21 | 9 |
| Pause | 508.8 µs | 106 | – |

With the nominal 5 µs, the pulse of data 2 would have 22.08 ticks and the value would be A instead of B.

**Step 3: status.** 8 = 1000 in binary. Bits 0 and 1 are 0: no error sign. Bit 3 is 1: in the short format, a slow message begins here. Bit 2 is its first bit, 0.

**Step 4: CRC.**

| Nibble | Old | Table[old] | New |
|---|---|---|---|
| 5 | 5 | 3 | 3 ⊕ 5 = 6 |
| B | 6 | 9 | 9 ⊕ B = 2 |
| 4 | 2 | 7 | 7 ⊕ 4 = 3 |
| B | 3 | A | A ⊕ B = 1 |
| 4 | 1 | D | D ⊕ 4 = 9 |
| A | 9 | C | C ⊕ A = 6 |
| end | 6 | 9 | **9** |

The result equals the CRC nibble. The frame is good.

**Step 5: values.** Channel 1 is 0x5B4 = 1460. Channel 2 arrives as B, 4, A, so it is 0xA4B = 2635. The sum 1460 + 2635 = 4095 is right.

The characteristic has (3800 − 200) ÷ 100 = 36 steps per percent. The position is (1460 − 200) ÷ 36 = **35 %**.

**Step 6: times.** The frame has 214 ticks and the pause 106: together 320 ticks. 320 × 4.8 = 1,536 µs. A short slow message needs 16 × 1.536 = 24.6 ms.

#### 4. Elsewhere

| | SENT | Analog voltage | LIN |
|---|---|---|---|
| Error visible | Yes, CRC and pulse checks | Only values outside the range | Yes, checksum |
| Sensors per wire | One | One | Several |
| Can the ECU ask? | No | No | Yes |
| New value | After each frame | At any time | When its slot comes |

Some sensors offer an extension in which the ECU triggers each frame with a pulse on the same wire. It is called SPC
(short PWM code).

**Related**
- [LIN](../../02_LIN/README.md)
- [Other buses in the reference package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/README.md)
- [Mechanisms in practice](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/19_Mechanisms-in-Practice/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
