---
id: ecu-bsw-io-services-n-03-external-io-chips
title: External IO chips
kind: concept
packages: [NeoIoExtDev, NeoIoSrv, Mcal, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "5.2, 7.11.3" }
  code:
    - { package: NeoIoExtDev, path: "NeoIoExtDev" }
    - { package: NeoIoExtDev, path: "NeoIoExtDev/neo_IoExtLib" }
    - { package: NeoIoExtDev, path: "NeoIoExtDev/neo_IoExtNull" }
    - { package: Mcal, path: "Mcal/neo_Msc" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
status: reviewed
---

# Cornell Notes

## Topic: External IO chips

### Cue Column
- Which kinds of modules belong to the external chips?
- Which part of a chip driver runs at once, and which part runs periodically?
- Why is the fault information of a chip always a little old?
- What does the driver do when the chip does not answer?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  S["Signal service"] -->|"set: at once"| D["Chip driver"]
  G["Diagnosis service"] -->|"read stored bits: at once"| D
  T["Periodic process"] -->|"runs the exchange"| D
  D -->|"data frame: switching bits"| C["External chip"]
  D -->|"commands: read faults"| C
  C -->|"answers"| D
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef os fill:#e0e0e0,color:#222222
  class S,G,D ecu
  class T,C os
```
*Requests are served at once. The talk with the chip has its own rhythm.*

A microcontroller pin carries only a few milliamperes. An **external IO chip** adds what is missing: strong
outputs, supply voltages, half bridges for motors, and fault detection.

Its driver has two faces. Upwards it looks like any other driver of the signal service. Downwards it speaks the
language of one chip: registers, commands and timing. AUTOSAR places such a driver in the IO hardware
abstraction, above the communication driver (SPI in the examples of the specification).

The link itself is explained in
[Serial links to companion chips](../../06_Other-Buses/README.md). This note is about the driver.

#### 2. In the Reference Package

##### What is in the folder

`NeoIoExtDev` has four kinds of module folders:

| Kind | Purpose |
|---|---|
| Chip drivers | One chip each |
| Sequencer modules | Parts for a driver chip that runs its own small programs |
| Generic output module | Extra functions for simple outputs |
| Helpers | Shared library, empty driver |

A folder is not a used chip. The package supports many variants. The generated configuration and the task
schedule show what one build really contains.

External chips differ by their role. An **invented** ECU for a small electric drive could have these three:

| Chip (invented) | Role |
|---|---|
| Power-stage chip | Digital and PWM outputs with fault detection |
| Half-bridge chip | A motor that turns in both directions |
| Supply chip | Supply voltages for the microcontroller and the sensors |

The rest of this note follows the driver of a power-stage chip.

##### Sequencer modules

Some loads, such as fast valves, need a current curve with steps in the microsecond range. A task on the
microcontroller is too slow for that. The sequencer chip has a program memory. The build
translates templates to **microcode**, stores it as data in the ECU software, and the driver loads it into the chip.
The microcontroller then only gives the start signal and the limits. Several modules can share the program
memory, so the build must also check who owns which part.

##### Switching: fast and direct

The set function of a chip driver runs in the task of the caller. In the driver of a power-stage chip it does this:

1. Check the id and the state of the device. Before the chip is initialised, the call returns `E_NOT_OK`.
2. Is a test pulse running on this stage? Then only store the wanted state and return `E_OK`. The end of the
   pulse will apply it.
3. Otherwise lock this output for a moment. A second caller at the same time gets `E_NOT_OK`.
4. Look at the configuration of the stage: is it switched by a pin or by the serial channel?
5. Set the pin, or change one bit in the data register of the serial channel.

After step 5 the software is finished. The hardware repeats the data frame all the time, so the new bit
goes out with the next frame.

##### Diagnosis: a rhythm of its own

The process of the chip driver runs in a periodic task. One run looks like this:

```mermaid
flowchart TB
  A["Check the read commands<br/>sent in the last run"] --> B{"All answers valid?"}
  B -->|"yes"| C["Decode one byte per stage<br/>into error and tested bits"]
  C --> D["Copy the bits to the stored result<br/>under a lock"]
  D --> E["Start a waiting test pulse,<br/>or send the next read commands"]
  B -->|"no"| F["Raise the error counter"]
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef err fill:#ffd6d6,color:#512321
  class A,B,C,D,E ecu
  class F err
```
*Answers from the last run come first, new requests come last.*

Three details of this driver matter for the reader of the bits:

- The stored bits are **collected** with a logical OR until somebody reads them. A short fault between two
  reads is not lost.
- An error bit without its tested bit is removed before the word is handed out.
- Only one test pulse runs at a time on the chip. The search for the next request continues behind the stage that
  was served last. So every stage gets its turn.

A test pulse needs exact timing, far below the period of a task. The driver borrows a hardware timer from the shared library
`neo_IoExtLib` and gives it back after the pulse.

##### When the chip does not answer

One lost answer is not a broken link. The driver therefore uses an error counter. It goes up fast and down
slowly. The numbers here are invented:

| Result of a run | Counter |
|---|---|
| Answers not valid | + 3, at most 12 |
| Answers valid | − 1, at least 0 |

When the counter has reached the upper limit, the driver marks all stages of the chip with a communication error at
the start of its next run. The diagnosis then knows that the electrical results are not usable.

##### Start-up

The generated startup code of `EcuM` shows this order: serial channel, shared library, chip driver,
signal service, diagnosis service. Each layer finds the one below it ready.

#### 3. Worked Example

The output `DemoOut1` (an invented name) hangs on the power-stage chip. At 13 ms its wire breaks while the stage is off.
When does the software know? The chip process has an invented period of 20 ms. It runs at 0, 20, 40, 60 ms and so on. We ignore run times.

| Time | Event |
|---|---|
| 0 ms | Chip process: evaluates old answers, sends read commands. The chip answers within 1 ms: no fault |
| 13 ms | The wire breaks. The chip measures it |
| 20 ms | Chip process: evaluates the answers from 0 ms, still good. Sends new read commands |
| 21 ms | The chip has answered: open load, tested |
| 40 ms | Chip process: evaluates this answer. The stored word now has the fault |

The delay is $40 - 13 = 27$ ms. In the worst case the wire breaks just after a read. Then the fault waits
almost 20 ms for the next read and 20 ms for its evaluation: almost **40 ms**, two periods.

Now the link fails completely, starting with the run at 60 ms. With the invented numbers the counter goes 3, 6, 9, 12.
It reaches the limit in the fourth bad run, at $60 + 3 \cdot 20 = 120$ ms. The run at 140 ms marks the stages. A good run
in between would take one step back.

#### 4. Elsewhere

In a small ECU, each output has its own simple transistor and pin. No driver process is needed, and a change is
visible at once. But the diagnosis then needs extra input pins.

Many projects buy the driver for such a chip as a **complex driver** from the chip maker. This is quick to
integrate. The signal interface is then different for each chip, so an adapter is needed to get the common
four functions.

| Question | One pin per output | Smart chip on a serial link |
|---|---|---|
| Pins on the microcontroller | One or two per output | A few for all outputs |
| Fault types | What the read-back shows | Four per stage, with tested bits |
| Age of the diagnosis | Time of the read | Up to two driver periods |
| New source of errors | – | The link itself |

**Related**
- [01 · IO signal services](01_io_signal_services.md)
- [02 · IO diagnosis services](02_io_diagnosis_services.md)
- [Complex drivers](../../12_Complex-Drivers/README.md)
- [IO hardware abstraction in general](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
