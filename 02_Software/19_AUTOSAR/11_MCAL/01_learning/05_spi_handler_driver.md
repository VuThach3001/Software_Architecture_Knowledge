---
id: ar-mcal-n-05-spi-handler-driver
title: SPI handler driver
kind: concept
packages: [Mcal, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_SPIHandlerDriver, section: "7.1, 7.2, 7.2.1, 7.2.3, 7.2.4, 8.3.4, 8.3.6, 8.3.9, 8.3.11, 8.3.14" }
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "page swr42" }
  code:
    - { package: Mcal, path: "Mcal/Spi/Spi.c" }
    - { package: configuration_output, path: "_neoout/Spi_Report.txt" }
    - { package: configuration_output, path: "_neoout/Spi_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Spi_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neo_Dma_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Isr_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: SPI handler driver

### Cue Column
- What are a channel, a job and a sequence?
- Which of them owns the chip select?
- E_OK came back. Has the transfer worked?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  S["Sequence<br/>what the user starts"] --> J1["Job 1<br/>chip select active"]
  S --> J2["Job 2<br/>chip select active"]
  J1 --> C1["Channel: command"]
  J1 --> C2["Channel: data"]
  J2 --> C3["Channel: status"]
  classDef mcal fill:#ffd6d6,color:#512321
  class S,J1,J2,C1,C2,C3 mcal
```
*A sequence contains jobs, a job contains channels. The chip select belongs to the job.*

SPI (serial peripheral interface) connects the microcontroller to chips on the same board.
Both sides send at the same time, one bit per clock. A **chip select** line tells one chip that it
is addressed.

Several drivers want to use the same bus. The standard module is therefore called
handler *and* driver: it sends data and it also queues the requests (page swr42 of the layered
architecture). It organises data on three levels (SWS_SPIHandlerDriver 7.2):

| Term | Meaning | Owns |
|---|---|---|
| **Channel** | One block of data with the same format | Data width, length, buffer |
| **Job** | One or more channels for one chip | Chip select, speed, priority |
| **Sequence** | One or more jobs | The unit that a user starts |

The chip select stays active for the whole job. Two words that must reach the chip in
one frame belong in the same job.

A job has a priority from 0 to 3, and 3 is the highest (7.2.3). An **interruptible** sequence allows
another sequence to run between two of its jobs (7.2.4). A running job is never cut.

The driver comes in three levels (7.1):

| Level | Transfer |
|---|---|
| 0 | Synchronous only: the caller waits |
| 1 | Asynchronous only: the caller continues, the driver reports later |
| 2 | Both |

Buffers also have two kinds (7.2.1). An **internal buffer** is inside the driver. An **external
buffer** belongs to the user, who must keep it stable until the end.

#### 2. In the Reference Package

The driver supports level 2: a caller can wait or continue. The project decides about buffers, priorities and
interruptible sequences. The numbers below are the **invented** electric drive of [note 01](01_mcal_overview.md):

| Item | Count (invented) |
|---|---|
| Hardware units | 2 |
| Chips | 3: a power-stage driver, a position sensor and a supply chip |
| Sequences | 20 |
| Jobs | 26 |
| Channels | 26, exactly one per job |

Most sequences are simple: 17 have one job, and three have three jobs: $17 + 3 \times 3 = 26$. This shape is common. One
register access to a chip is one job, and a longer sequence reads several registers in a fixed order. Most jobs can
share the lowest priority. Give a higher one only to a chip that must not wait. A sequence that may not be interrupted
delays all others, so keep such sequences few and short.

**The clients do not call the standard transmit functions directly.** They use a vendor
wrapper around `Spi_AsyncTransmit` and `Spi_SyncTransmit`. The reason is start-up:

| Phase | What the wrapper does |
|---|---|
| Before the OS runs | It waits until the driver is idle and sends synchronously, without DMA |
| After an init task has switched the mode | It queues the sequence and returns at once |
| Shutdown | The driver goes back to synchronous sending |

A client calls one function in all phases. It does not need to know whether interrupts
already work.

**The end of a job comes from DMA.** For queued
transfers a unit has two DMA channels: one sends, one receives. When the receive channel is done,
its DMA interrupt calls the SPI handler. So the end of a job is seen by `neo_Dma`, not by the SPI
unit. A synchronous transfer is different: the CPU moves every word itself and polls the unit until
the last word has arrived.

**A rule for every caller.** In the standard, `E_OK` from a transmit function means that the request was
accepted (8.3.11). It says nothing about the data. The result comes from `Spi_GetSequenceResult`. Use the
received data only when this result is good.

#### 3. Worked Example

The power-stage driver of the invented drive pulls its interrupt line. The software must read the reason. Follow the chain.

```mermaid
sequenceDiagram
  participant K as Power-stage driver
  participant I as Icu
  participant V as Chip driver
  participant S as Spi
  participant D as neo_Dma
  K->>I: Falling edge on the interrupt line
  I->>V: Notification
  V->>S: Start sequence with 3 jobs
  loop Each job
    S->>D: Send and receive words
    D-->>S: Interrupt, job received
  end
  S-->>V: End of sequence
```
*Icu, the chip driver, Spi and neo_Dma work together to ask one chip one question.*

How long is the bus busy? The three jobs hold 2, 4 and 8 words of 16 bits (invented).

1. Words: $2 + 4 + 8 = 14$.
2. Bits: $14 \times 16 = 224$.
3. Assume a bus speed of 2 Mbit/s. This value is invented. The data phase then takes $224 / 2 = 112$ µs, plus a
   short chip-select delay for each job.

The 112 µs are calculated, not measured. The point is the size: a waiting caller would
lose more than a tenth of a millisecond. With the queue, the interrupt handler starts the transfer and is
free again. The real speed of a chip is in the generated report. A chip without a speed of its own gets the
default of its SPI unit.

The receive buffer is valid only after the end notification. Reading it earlier gives the answer
to an older question.

#### 4. Elsewhere

A small ECU with one external chip can use level 0. The code is simple, and the caller waits. The
alternative for many short transfers is internal buffers. The driver then keeps a copy, and the
user may reuse its own memory at once. The price is more RAM and one more copy.

**Related**
- [04 · GPT ICU PWM](04_gpt_icu_pwm.md)
- [06 · Watchdog driver](06_watchdog_driver.md)
- [DMA](../../../03_Microcontrollers/07_DMA/README.md)
- [I/O hardware abstraction](../../12_IO-Hardware-Abstraction-and-CDD/README.md)
- [Complex drivers](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/12_Complex-Drivers/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
