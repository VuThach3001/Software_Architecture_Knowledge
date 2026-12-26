---
id: ecu-mechanisms-in-practice-n-10-smart-chip-registers-and-start-up
title: "Smart chips: registers and start-up"
kind: concept
packages: [NeoIoExtDev, NeoIoSrv, Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_SPIHandlerDriver, section: "7.2, 10.2.8" }
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.11.3" }
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "6.2" }
  code:
    - { package: NeoIoExtDev, path: "NeoIoExtDev/neo_IoExtLib" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigDio" }
    - { package: Mcal, path: "Mcal/Spi" }
    - { package: NeoConf, path: "NeoConf/NeoIoExtDev" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
status: reviewed
---

# Cornell Notes

## Topic: Smart chips: registers and start-up

### Cue Column
- How does a configuration parameter become a word on the SPI bus?
- Why does a driver read back what it has written?
- Why are the outputs released last?
- When do I write a register, and when do I only switch an output?
- How does an error counter separate one lost answer from a dead link?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Reset<br/>known values"] --> B["Write<br/>all settings"]
  B --> C["Read back"]
  C --> D{"Equal?"}
  D -->|"yes"| E["Release<br/>outputs"]
  D -->|"no"| F["Handle the<br/>difference"]
  E --> G["Cyclic work:<br/>switch, read faults"]
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef err fill:#ffd6d6,color:#512321
  class A,B,C,D,E,G ecu
  class F err
```
*The general start-up pattern of a chip with registers. The outputs come last. How a difference is handled is a decision of each project.*

A **smart chip** is an external circuit with its own **registers**: small memory cells that hold settings, wanted output states and fault results. The controller reaches them over a
serial link such as SPI.

Two kinds of information travel:

- **Settings**, for example a current limit. They are written once at start.
- **States**, for example "output 3 on" or "output 3 has a broken wire". They travel all the time.

A lost setting is dangerous, because nothing looks wrong at first. So a good driver follows four rules:

1. Start from a known state, with a reset of the chip.
2. Read back each setting and compare it.
3. Release the outputs only after all comparisons were good.
4. Let "not ready" be the first state of the driver, so that a forgotten step cannot look like success.

#### 2. In the Reference Package

##### Who takes part

| Package | Part |
|---|---|
| `NeoConf` | Settings of the chip and of each output; the signals in the IO service files |
| `NeoIoExtDev` | One driver per chip, and the shared library `neo_IoExtLib` |
| `NeoIoSrv` | The signal service, which knows only signal names |
| `Mcal` | The drivers for the serial links |
| `_neoout` | Generated register tables, signal tables, start-up list, reports |

##### From parameter to bits

The configuration holds readable parameters. The generator knows the **register map**: which parameter
belongs to which bits at which address. It writes finished numbers into a table in `_neoout`, and the driver sends the table.

So a wrong bit has three possible places: the parameter, the map or the transfer. Calculate the value by hand and compare it with the table. If
the table is right, the first two are fine.

##### The start-up list

The generated start-up code of `EcuM` calls the initialisation functions. A layer starts after the layer that it needs:
the serial link, then the chip driver, then the signal service. A chip may also need a waiting time after its supply is on (data sheet).

##### Two ways to an output

| | Switching path | Register path |
|---|---|---|
| Purpose | Output on or off | Change a setting |
| Used | Again and again | Mostly at start |
| Speed | Direct pin or a frame that repeats | One command, sent at once or by the next cyclic run |
| Danger | Old state until the next frame | Two callers change bits of the same register |

The register path needs a **shadow**: a copy of the last written value in RAM. The caller changes only its own bits in the shadow and then sends the whole register. No other caller may
interrupt this ([note 14](14_share_data_between_tasks_and_cores.md)).

##### Cyclic work

A serial transfer takes time, so a cyclic driver does not wait for it. A useful order in each run is:

1. Look at the answers to the requests of the last run.
2. Are they valid? Then decode the faults ([note 09](09_power_stage_faults_and_test_pulses.md)). If not, raise the error counter.
3. Check a bit that shows a reset of the chip. After a reset all settings are back at their start values.
4. Send the next requests.

##### How to choose a base for a new chip

Compare the new data sheet with the existing drivers in this order:

| Question | Why it matters |
|---|---|
| Which serial link? | It decides the lower half of the driver |
| Does the answer come in the same transfer or in the next one? | It changes each read function |
| How is a transfer protected: parity, checksum, counter? | It decides the check of each answer |
| Who switches the outputs: pins, a register, a repeating frame? | It decides the set function |
| Does the chip send "tested" bits? | If not, the driver must calculate them |

Take the driver with the same link and the most similar protection. Then plan the connections: parameters, generator, device entry in the signal
service, start-up list, cyclic call, locks, fault reporting.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| All outputs of one chip are dead | Supply, serial link, state of the driver | Something that all outputs share is wrong |
| One output is dead, the others work | Signal table, polarity, fault of this output | The chip and the link are good |
| Comparison fails for one register | Bits that the chip changes itself or that are read only | The comparison needs a mask |
| Comparison fails for all registers | Chip select, clock mode, answer one transfer later | The driver reads the wrong answer |
| Outputs go off together during operation | Reset bit, supply of the chip | The chip has restarted |
| Error counter rises now and then | Wires, clock speed, load of the bus | Single disturbed transfers |

#### 3. Worked Example

All names and numbers are invented. `DemoPsc` has 8 outputs and takes words of 16 bits:

| Bit 15 | Bits 14 to 9 | Bits 8 to 1 | Bit 0 |
|---|---|---|---|
| 1 = write | Address | Data | Parity: the number of ones in the word is odd |

| Address | Register | Content |
|---|---|---|
| 0x02 | `OUT` | One bit per output, output 1 = bit 0 |
| 0x10 | `TESTCUR` | Test current for open load, one bit per output |
| 0x11 | `LIMIT` | Current limit of outputs 1 to 4, two bits each: 0 = 0.5 A, 1 = 1 A, 2 = 2 A, 3 = 4 A |
| 0x1F | `RELEASE` | 1 = outputs released |

**Parameter to register.** Outputs 1 to 4 need 2 A, 0.5 A, 1 A and 4 A. `FanDemo_Rly` is output 3. The codes are 2, 0, 1, 3. Output 1 is in the lowest bits:

0b 11 01 00 10 = **0xD2**

**Register to word.** Write bit 0x8000, address 0x11 << 9 = 0x2200, data 0xD2 << 1 = 0x01A4. The sum is 0xA3A4. It has 7 ones, which is odd, so the parity bit is 0: **0xA3A4**.

A second one: test current for outputs 1 to 4 is data 0x0F. 0x8000 + 0x2000 + 0x001E = 0xA01E has 6 ones. The parity bit must be 1: **0xA01F**.

**Read back.** The read command for `LIMIT` is 0x2200 with 2 ones, so 0x2201. `DemoPsc` answers in the *next* transfer with the same layout and bit 15 = 0. The good answer is
0x2200 + 0x01A4 = 0x23A4, 6 ones, so 0x23A5.

| Answer | Ones | Data | Result |
|---|---|---|---|
| 0x23A5 | 7 | 0xD2 | Good |
| 0x23A1 | 6 | – | Parity wrong: communication error, the data say nothing |
| 0x23C5 | 7 | 0xE2 | Transfer good, value wrong: output 3 has 2 A instead of 1 A |

The third row shows why the driver needs both checks.

**Time of the start-up.** The chip has 10 setting registers. Writing needs 10 transfers. Reading needs 11, because each answer comes one transfer later. At 2 Mbit/s a word takes 8 µs, plus
2 µs pause: 21 × 10 µs = **210 µs**.

**Switching.** Output 3 goes on while all others are off. `OUT` = 0x04, so 0x8000 + 0x0400 + 0x0008 = 0x8408 with 3 ones: **0x8408**. If output 1 is already on, the
shadow is 0x01 and the new value 0x05. The word is 0x840A with 4 ones: 0x840B. Without the shadow the driver would send 0x04 and switch output 1 off.

**Error counter.** The driver reads every 20 ms. A bad answer adds 5 (at most 15), a good one subtracts 2 (at least 0). At 15 the link counts as broken, at 0 as healed.

- Dead link: 5, 10, 15. Broken in the third bad run, 40 ms after the first.
- Every second answer bad: 5, 3, 8, 6, 11, 9, 14, 12, 15. Broken in the ninth run.
- Every fourth answer bad: 5, 3, 1, 0. The counter returns to 0 and never reaches 15.
- Healing from 15 needs 8 good answers, 160 ms.

The step sizes set the accepted share of bad answers. The limit sets the reaction time.

#### 4. Elsewhere

In AUTOSAR a SPI transfer is built from **channels** (data), **jobs** (one chip select) and **sequences** (jobs in a row). One 16-bit word of `DemoPsc` is a channel in a job
of its own, and the start-up table can be one sequence (SWS_SPIHandlerDriver 7.2). The settings of the link, for example the baud rate, belong to the external device (10.2.8).

The IO hardware abstraction shows a power-stage driver above SPI, DIO and PWM as an example (7.11.3). A chip with special timing can also get a complex driver.
Its guideline asks for protected critical sections and names `Det` and `Dem` for errors (6.2).

Linux uses the same idea of a shadow: its *regmap* layer keeps a cache of the registers and offers a function that changes only some bits.

**Related**
- [IO services](../../11_Basic-Software/11_IO-Services/README.md) · [Other buses](../../11_Basic-Software/06_Other-Buses/README.md) · [Start-up and shutdown](../../08_Startup-and-Shutdown/README.md)
- [SPI in general](../../../../03_Interfaces-and-Protocols/01_Basic/03_SPI/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
