---
id: ecu-mechanisms-in-practice-n-07-sent-sensor-from-the-data-sheet
title: A SENT sensor from the data sheet
kind: concept
packages: [NeoSentStack, NeoDELib, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5" }
  code:
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentDrv" }
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentIf" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensDd" }
    - { package: NeoConf, path: "NeoConf/NeoSentStack/neo_SentIf" }
    - { package: configuration_output, path: "_neoout/neo_SentDrv_report.txt" }
  ref:
    - { title: "SAE J2716, SENT: Single Edge Nibble Transmission for Automotive Applications" }
status: reviewed
---

# Cornell Notes

## Topic: A SENT sensor from the data sheet

### Cue Column
- Which lines of the data sheet become settings?
- How long is one frame, and how do you calculate it by hand?
- What does the CRC protect, and what not?
- Why can a dead sensor still show a healthy pressure?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["Sync pulse<br/>56 ticks"] --> T["Status<br/>1 nibble"]
  T --> A["Channel 1<br/>3 nibbles"]
  A --> B["Channel 2<br/>3 nibbles"]
  B --> C["CRC<br/>1 nibble"]
  C --> P["Pause pulse<br/>fills the frame"]
  P -.->|"next frame"| S
  classDef time fill:#e0e0e0,color:#222222
  classDef data fill:#cfe8ff,color:#152f43
  classDef check fill:#ffe4b3,color:#443000
  class S,P time
  class T,A,B data
  class C check
```
*One frame of the invented sensor. The time between two falling edges carries the information.*

SENT (SAE J2716) sends sensor values over one signal wire, only from the sensor to the ECU. The unit of time is the **tick**. A **nibble** is a
number of 4 bits, 0 to 15. It is sent as one pulse with a length of **12 ticks + value**. So a nibble lasts 12 to 27 ticks.

- The **sync pulse** (also called calibration pulse) is always 56 ticks long. The receiver measures it and knows the real tick of this sensor.
- The **status nibble** has two bits for the sensor maker, for example an error sign, and two bits for the slow channel.
- One to six **data nibbles** carry the measured values. This is the **fast channel** data. Six nibbles can hold two values of 12 bits.
- The **CRC nibble** is a check number over the data nibbles. The status nibble is not included.
- An optional **pause pulse** makes all frames equally long.

The **slow channel** sends other data, for example a part number, in small pieces. In the short format, 16 frames
together carry one slow message, in the enhanced format 18. The sensor needs no address and the ECU cannot ask again.

#### 2. In the Reference Package

##### From the data sheet to the setting

All FanDemo values are invented.

| Data sheet says | FanDemo | Setting | What follows from it |
|---|---|---|---|
| Tick time | 5 µs | Tick | Clock divider of the receiver |
| Data nibbles | 6 | Nibble count | Frame check |
| Layout | 12 + 12 bits, second value with the low nibble first | Channel lengths and order | Order of the nibbles in the result |
| Pause pulse, frame length | Yes, 300 ticks | Pause pulse, frame time | Time limit for silence |
| CRC method | The newer method, with an extra zero nibble | CRC option | Which check number is right |
| Slow format | Short | Slow format, table of message ids | Memory for slow messages |
| Transfer function | 0 bar = 500, 10 bar = 3500 | Characteristic | Calibration, no new code |
| Reserved raw values | List in the data sheet | Raw limits | Fault check of the sensor |

The board gives the rest: the receiver, its channel and the pin. These three must belong together.

##### Which part does what

1. One values file in `NeoConf/NeoSentStack/neo_SentIf` describes each sensor. It serves the driver and the interface.
2. The generators write the tables for both modules, and a readable report, `neo_SentDrv_report.txt`. Compare this report with the
   data sheet first.
3. At run time the receiver hardware measures the pulses. An interrupt of `neo_SentDrv` takes the frame.
4. `neo_SentIf` splits it into channels and keeps status and counters.
5. The device part from `NeoDELib` turns the raw value into a pressure, like for an analog sensor
   ([note 06](06_analog_sensor_step_by_step.md)).

##### What a receiver checks

| Check | Question |
|---|---|
| Sync pulse | Is it 56 ticks long, within the allowed clock error? Does it fit to the sync pulse before? |
| Nibble length | Is each nibble between 12 and 27 ticks? |
| Nibble count | Are there as many nibbles as configured? |
| CRC | Does the check number fit to the data? |

A frame that passes can still be useless: the sensor may report an internal error in the status nibble or as a reserved raw value. The
CRC knows nothing about the meaning. It is also small: it finds each single wrong nibble, but about 1 of 16 completely random frames passes.

##### Silence is not the same as bad frames

| | Silence | Bad frames |
|---|---|---|
| On the wire | No falling edges | Edges, but wrong |
| Typical cause | Broken wire, no sensor supply, short circuit | Noise, wrong tick, wrong nibble count, wrong CRC option |
| Who notices | A cyclic check with a clock. Without edges there is no interrupt | The receiver, at each frame |
| Counters | Counter of received frames stands still | Counter of errors rises |
| Next measurement | Level of the line: always low or always high? | Pulse lengths with an oscilloscope |

After the last good frame, the raw value stays in memory. A variable does not know how old it is. So a good interface gives three
things: the value, a counter or age, and a quality. A user of the value must look at the quality.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| No frame at all | Supply and level of the line, then receiver, channel and pin | No edges reach the receiver |
| Sync errors in all frames | Tick setting | The sync pulse is outside the allowed range |
| CRC errors in all frames, pulse lengths good | CRC option, nibble count | Sensor and receiver calculate differently |
| CRC errors now and then | Wire, ground, noise | Single edges are moved |
| Channel 1 right, channel 2 jumps | Nibble order of channel 2 | High and low nibble are exchanged. The CRC is still right |
| Raw value right, pressure wrong | Characteristic | Wrong transfer function or unit |
| Pressure is constant | Frame counter and quality | Old value after silence |

#### 3. Worked Example

`FanDemo_pOil` measures 4.0 bar. Channel 2 carries the temperature inside the sensor, 65 °C. Its transfer function is raw ÷ 20 − 40.

**Raw values**
- Pressure: 300 steps per bar. 500 + 4.0 × 300 = 1700 = 0x6A4. Nibbles: 6, A, 4.
- Temperature: (65 + 40) × 20 = 2100 = 0x834. The low nibble comes first: 4, 3, 8.

**CRC.** The polynomial is x⁴ + x³ + x² + 1 and the start value is 5. With the table below, each step is: new = data nibble XOR table[old].

| Old | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | A | B | C | D | E | F |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Table | 0 | D | 7 | A | E | 3 | 9 | 4 | 1 | C | 6 | B | F | 2 | 8 | 5 |

Start 5. Nibble 6: 3 XOR 6 = 5. Nibble A: 3 XOR A = 9. Nibble 4: C XOR 4 = 8. Nibble 4: 1 XOR 4 = 5. Nibble 3: 3 XOR 3 = 0. Nibble 8:
0 XOR 8 = 8. The extra zero nibble: table[8] = **1**. An older method without this last step would give 8. A wrong CRC option therefore rejects this
healthy frame.

**Frame time**

| Part | Values | Ticks | Time |
|---|---|---:|---:|
| Sync pulse | – | 56 | 280 µs |
| Status | 0 | 12 | 60 µs |
| Channel 1 | 6, 10, 4 | 18 + 22 + 16 = 56 | 280 µs |
| Channel 2 | 4, 3, 8 | 16 + 15 + 20 = 51 | 255 µs |
| CRC | 1 | 13 | 65 µs |
| **Sum** | | **188** | **940 µs** |
| Pause pulse | – | 300 − 188 = 112 | 560 µs |
| **Frame** | | **300** | **1,500 µs** |

Does the longest frame fit? Eight nibbles with the value 15: 56 + 8 × 27 = 272 ticks. 28 ticks remain. SAE J2716 asks for a pause pulse of at least 12 ticks (check the
data sheet), so the frame length is possible.

**Clock divider.** With an invented receiver clock of 20 MHz, one tick has 20 × 5 = 100 clock periods.

**A slow sensor clock.** The receiver measures 294 µs for the sync pulse. The real tick is 294 ÷ 56 = 5.25 µs. A pulse of
115.5 µs then has 22 ticks and the value 10. With the nominal 5 µs you would get 23.1 ticks and the wrong value 11.

**Wrong nibble order.** If the receiver takes channel 2 as 0x438 = 1080, the temperature is 1080 ÷ 20 − 40 = 14 °C instead of 65 °C. No frame check
fails.

**Slow message.** 16 × 1.5 ms = 24 ms. A sensor that sends ten different messages in turn repeats each one after 240 ms.

**Silence.** `NeoTask_Demo_10ms` compares the frame counter with its last run. In 10 ms, 10 ÷ 1.5 = 6.7 frames should arrive, so 6 or 7. If the
sensor dies, the task sees "no change" between 10 and 20 ms after the last frame. Until then, and also afterwards, the memory still
holds 1700, which looks like a perfect 4.0 bar. FanDemo therefore sets the quality to "frozen" at once. After the debounce it uses a
substitute value ([note 04](04_from_bad_signal_to_stored_fault.md)).

#### 4. Elsewhere

AUTOSAR R19-11 has no SENT module, so the usual place is a complex driver. The guideline names complex sensor evaluation as a main goal of such a driver
(EXP CDDDesignAndIntegrationGuideline 5).

An analog output is simpler, but noise changes the value and no check number shows it. A bus such as SPI, I²C or LIN lets the ECU ask again.
SENT cannot do this, but it needs only one signal wire and simple electronics.

**Related**
- [03 · Signal quality and substitute values](03_signal_quality_and_substitute_values.md)
- [Other buses](../../11_Basic-Software/06_Other-Buses/README.md): the SENT software stack
- General: [SENT](../../../../03_Interfaces-and-Protocols/05_Automotive/05_SENT/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
