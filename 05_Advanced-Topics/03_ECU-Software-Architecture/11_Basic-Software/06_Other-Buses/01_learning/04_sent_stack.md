---
id: ecu-bsw-other-buses-n-04-sent-stack
title: SENT stack
kind: flow
packages: [NeoSentStack, NeoDELib, NeoOs, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5" }
  code:
    - { package: configuration_output, path: "_neoout/neo_SentDrv_report.txt" }
    - { package: configuration_output, path: "_neoout/neo_SentIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Isr_Cfg.c" }
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentDrv/neo_SentDrv_Isr.c" }
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentIf/neo_SentIf_GetChData.c" }
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentIf/neo_SentIf_1ms_Proc.c" }
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentIf/neo_SentIf_2ms_Proc.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C2_Q1_10ms.c" }
status: draft
---

# Cornell Notes

## Topic: SENT stack

### Cue Column
- How do falling edges become a number?
- Which part does the hardware do, and which part the software?
- On which cores does one value travel to the application?
- Who notices that a sensor is silent?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  E["Falling edges"] --> H["SENT receiver<br/>measures, checks CRC"]
  H --> D["neo_SentDrv<br/>interrupt, core 3"]
  D --> I["neo_SentIf<br/>stores and decodes"]
  I --> L["NeoDELib<br/>scales and filters"]
  L --> T["10 ms task<br/>physical value, core 2"]
  T --> A["Application<br/>several cores"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef cdd fill:#fff3b0,color:#443a10
  classDef app fill:#cfe8ff,color:#16324a
  class H mcal
  class D,I cdd
  class L,T,A app
```
*One sensor value from the wire to the application. The interrupt already does the first filter step.*

SENT (SAE J2716) is a one-way link from a sensor to an ECU. It needs one signal wire. The data is in
the time between two **falling edges**, counted in **ticks** of the sensor.

| Part of a fast message | Length in ticks |
|---|---|
| Calibration pulse | 56 |
| One nibble (4 bits, value 0 to 15) | 12 + value |
| Pause pulse, optional | Fills up to a fixed message length |

A message has one status nibble, up to six data nibbles and one CRC nibble. The calibration pulse tells
the receiver how long a tick of this sensor really is. The status nibble also carries single bits of a
**slow message**. In the enhanced format, 18 fast messages together carry one slow message, for example
with a sensor type or a temperature.

AUTOSAR has no standard module for SENT. The usual place is a complex driver. Its main goal in the
guideline is complex sensor evaluation and actuator control with direct access to the microcontroller.

#### 2. In the Reference Package

##### Is it used?

Yes. The counts below were made from the entries of the generated report `neo_SentDrv_report.txt`. The
buffers were counted in the generated configuration.

| Item | Count |
|---|---|
| Receiver modules | 2, with 6 and 7 sensors |
| Sensors | 13, all received by hardware, all with six data nibbles |
| Service by interrupt | 13. The option to use DMA is not used |
| Sensors with a pause pulse | 11 |
| Sensors with slow messages | 13, all in the enhanced format |
| Sensors with a buffer for slow messages | 8 |

Several sensors put two values in one message, a first and a second **channel**.

##### Four interrupts on one core

Each receiver module has a data interrupt and an error interrupt. All four run on core 3 with the same
priority. At that point the hardware has already measured the ticks and checked the message. The data
interrupt then works through these steps for each sensor of its module that has a new message:

1. Read the data, the CRC nibble and the time stamp from the registers. Clear the flag.
2. Split the data word into nibbles.
3. Set the status bits "new message" and "new value in channel 1 or 2".
4. Copy everything to the interface structure under a lock.
5. Call the configured callback.
6. If a slow message is complete, store it as well.

The error interrupt handles messages that the hardware rejected, for example after a CRC error. It sets
status bits and counts the error.

##### Ways to the user

| Way | How the value is read |
|---|---|
| A callback for each channel | The callback asks `neo_SentIf_GetChData` for its channel |
| A callback for the whole message | The callback gets a pointer to the message |
| On request | The driver stores each message, and `neo_SentIf` has functions to read it later |

A callback runs inside the interrupt. The first way is the most common one. Ten of the eleven channel
callbacks belong to the device library `NeoDELib`. Each is a small generated reader, and all ten call the same
functions. A sensor is a set of parameters around common code.

##### From the raw value to the application

Follow one temperature sensor with a channel callback:

1. **Core 3, interrupt.** The generated reader fetches the 12-bit number. It checks the status, turns
   the number into the internal raw signal and puts it through a filter.
2. **Core 2, start of `NeoTask_C2_Q1_10ms`.** A generated copy function brings the filtered value into
   the task. The task works with this copy until it ends.
3. **Core 2, same task.** A first process turns the raw signal into a temperature with a characteristic
   curve. A second process checks the value and can replace it with a model or default value.
4. **Core 2, end of the task.** Another copy function publishes the temperature.
5. **Cores 0 and 1.** A 20 ms task and a 1 ms task copy it at their own start and use it.

The receiver, the scaling and the user are in three different contexts. No one waits for anyone, but
each step can add up to one period of the next task to the age of the value.

##### Slow messages and silence

Two more processes belong to `neo_SentIf`:

- **1 ms, core 1.** It takes the last slow message of a sensor and puts it into the table of this sensor,
  with one place for each message id. There are eight tables, for up to 64 ids each. Readers later ask
  for one id.
- **2 ms, core 2.** It looks at the frame counter of each sensor. A silent sensor cannot cause an
  interrupt, so only a clock can detect it. If the counter has not moved within the configured time,
  the process checks whether there are still edges and sets the matching status bits. It can also call
  an error callback.

#### 3. Worked Example

Decode one message with invented data. The nominal tick is 3 µs. This sensor is slow: its tick is
3.3 µs. That is 10 % too long.

**Tick length.** The receiver measures 184.8 µs for the calibration pulse. $184.8 / 56 = 3.3$ µs.

**First data nibble.** The receiver measures 56.1 µs. $56.1 / 3.3 = 17$ ticks. $17 - 12 = 5$.

What if the receiver used the nominal tick? $56.1 / 3 = 18.7$, so about 19 ticks and the value 7. The
calibration pulse prevents this error.

**All nibbles.** Status 0, data 5, A, 3, 7, 0, 2 and CRC 9 (the CRC value is assumed).

- Channel 1 uses the first three nibbles: 0x5A3 = 1443.
- Channel 2 uses the other three. Many formats send them in reverse order, so 2, 0, 7: 0x207 = 519.

**Message length.** Eight nibbles have a base of $8 \times 12 = 96$ ticks. Their values add up to
$0+5+10+3+7+0+2+9 = 36$. With calibration: $56 + 96 + 36 = 188$ ticks. That is $188 \times 3.3 = 620.4$ µs.

**Physical value.** Assume a sensor with 8 steps per kelvin and an offset of 50 °C.
$1443 / 8 - 50 = 130.4$ °C.

**Age.** Assume a new message every 1 ms. The value was measured before the message began, so it is
already 0.62 ms old in the interrupt. The 10 ms task may start just before the next message arrives, so
add up to 1 ms. A 20 ms task that reads the result may add the 10 ms run and its own waiting time. This
is fine for a slow temperature. A fast pressure signal needs a shorter way.

#### 4. Elsewhere

Many smaller ECUs read the same sensors as an analogue voltage. That needs an ADC channel and gives a
value at any moment, but noise and ground shifts enter the result, and there is no CRC.

On microcontrollers without a SENT receiver, a timer input measures the edges and software calculates
the nibbles. The driver source here has such a variant too. This build configures zero sensors for it.

**Related**
- [05 · Serial links to companion chips](05_serial_links_to_companion_chips.md)
- [I/O hardware abstraction and complex drivers](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)
- [Package page: NeoSentStack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
