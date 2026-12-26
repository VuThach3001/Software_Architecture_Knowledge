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
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentIf" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: SENT stack

### Cue Column
- How do falling edges become a number?
- Which part does the hardware do, and which part the software?
- Through which contexts does one value travel to the application?
- Who notices that a sensor is silent?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  E["Falling edges"] --> H["SENT receiver<br/>measures, checks CRC"]
  H --> D["neo_SentDrv<br/>interrupt"]
  D --> I["neo_SentIf<br/>stores and decodes"]
  I --> L["NeoDELib<br/>scales and filters"]
  L --> T["Cyclic task<br/>physical value"]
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

##### What the configuration describes

The generated report `neo_SentDrv_report.txt` has one entry per sensor. The next table shows what to look for. All
numbers are **invented**:

| Item | In the invented ECU |
|---|---|
| Receiver modules | 3, with 1, 2 and 2 sensors |
| Way of reception | Hardware for all 5. A software receiver on a timer input is the alternative |
| Service of the receiver | Interrupt. DMA is an option of the driver |
| Sensors with a pause pulse | 4 |
| Sensors with slow messages | 5 |
| Sensors with a buffer for slow messages | 2 |

The last two rows differ on purpose. A sensor may send slow messages that nobody needs. Only a sensor with a buffer
costs RAM and run time for them.

A sensor can put two values in one message, a first and a second **channel**.

##### Two interrupts per module

Each receiver module has a data interrupt and an error interrupt. The interrupt configuration of the project chooses
their core and priority. At that point the hardware has already measured the ticks and checked the message. The data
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

A callback runs inside the interrupt. The first way is the most common one. Most channel
callbacks belong to the device library `NeoDELib`. Each is a small generated reader, and all of them call the same
functions. A sensor is a set of parameters around common code.

##### From the raw value to the application

Follow one temperature sensor with a channel callback:

1. **Interrupt.** The generated reader fetches the 12-bit number. It checks the status, turns
   the number into the internal raw signal and puts it through a filter.
2. **Start of the evaluation task.** This is a periodic task. A generated copy function brings the filtered value into
   the task. The task works with this copy until it ends.
3. **Same task.** A first process turns the raw signal into a temperature with a characteristic
   curve. A second process checks the value and can replace it with a model or default value.
4. **End of the task.** Another copy function publishes the temperature.
5. **Other tasks, also on other cores.** They copy it at their own start and use it.

The receiver, the scaling and the user are in three different contexts. No one waits for anyone, but
each step can add up to one period of the next task to the age of the value.

##### Slow messages and silence

Two more periodic processes belong to `neo_SentIf`. The schedule report of a project shows their tasks:

- **The process for slow messages.** It takes the last slow message of a sensor and puts it into the table of this sensor,
  with one place for each message id. Only sensors with a buffer have such a table. Readers later ask
  for one id.
- **The process for silence.** It looks at the frame counter of each sensor. A silent sensor cannot cause an
  interrupt, so only a clock can detect it. If the counter has not moved within the configured time,
  the process checks whether there are still edges and sets the matching status bits. It can also call
  an error callback.

#### 3. Worked Example

Decode one message with invented data. The nominal tick is 5 µs. This sensor is slow: its tick is
5.5 µs. That is 10 % too long.

**Tick length.** The receiver measures 308 µs for the calibration pulse. $308 / 56 = 5.5$ µs.

**First data nibble.** The receiver measures 93.5 µs. $93.5 / 5.5 = 17$ ticks. $17 - 12 = 5$.

What if the receiver used the nominal tick? $93.5 / 5 = 18.7$, so about 19 ticks and the value 7. The
calibration pulse prevents this error.

**All nibbles.** Status 0, data 5, A, 3, 7, 0, 2 and CRC 9 (the CRC value is assumed).

- Channel 1 uses the first three nibbles: 0x5A3 = 1443.
- Channel 2 uses the other three. Many formats send them in reverse order, so 2, 0, 7: 0x207 = 519.

**Message length.** Eight nibbles have a base of $8 \times 12 = 96$ ticks. Their values add up to
$0+5+10+3+7+0+2+9 = 36$. With calibration: $56 + 96 + 36 = 188$ ticks. That is $188 \times 5.5 = 1034$ µs.

**Physical value.** Assume a sensor with 8 steps per kelvin and an offset of 50 °C.
$1443 / 8 - 50 = 130.4$ °C.

**Age.** Assume a new message every 2 ms and an evaluation task with a period of 20 ms (invented). The value was measured
before the message began, so it is already 1.03 ms old in the interrupt. The evaluation task may start just before the next
message arrives, so add up to 2 ms. A reader in another task may start just before the next result is published, so add up to
20 ms. Without run times this is at most $1.03 + 2 + 20 = 23.03$ ms. This is fine for a slow temperature. A fast pressure
signal needs a shorter way.

#### 4. Elsewhere

Many smaller ECUs read the same sensors as an analogue voltage. That needs an ADC channel and gives a
value at any moment, but noise and ground shifts enter the result, and there is no CRC.

On microcontrollers without a SENT receiver, a timer input measures the edges and software calculates
the nibbles. The driver source here has such a variant too.

**Related**
- [05 · Serial links to companion chips](05_serial_links_to_companion_chips.md)
- [I/O hardware abstraction and complex drivers](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)
- [Package page: NeoSentStack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
