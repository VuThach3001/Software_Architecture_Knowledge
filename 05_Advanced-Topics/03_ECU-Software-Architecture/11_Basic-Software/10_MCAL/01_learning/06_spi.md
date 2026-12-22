---
id: ecu-bsw-mcal-n-06-spi
title: SPI
kind: concept
packages: [Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_SPIHandlerDriver, section: "7.2.4, 7.2.4.1, 7.3, 8.3.4" }
  code:
    - { package: Mcal, path: "Mcal/Spi/Spi.c" }
    - { package: Mcal, path: "Mcal/Spi" }
    - { package: NeoConf, path: "NeoConf/Mcal/Spi/Spi_Cfg_SchM.h" }
    - { package: configuration_output, path: "_neoout/Spi_PBcfg_HwDpdt.c" }
    - { package: configuration_output, path: "_neoout/Spi_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_Dma_PBcfg.c" }
status: draft
---

# Cornell Notes

## Topic: SPI

### Cue Column
- On which core does the SPI handler run when core 1 asks for a transfer?
- How does the driver start an interrupt on another core without the operating system?
- How long can a high-priority sequence wait?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  state "Idle" as I
  state "Check queue" as Q
  state "Start job" as J
  state "Start channel" as C
  state "Finish channel" as F
  state "Finish job" as E
  I --> Q: transmit request
  Q --> J: sequence found
  Q --> I: queue empty
  J --> C
  C --> F: DMA interrupt
  F --> C: next channel
  F --> E: last channel
  E --> Q
  E --> J: sequence not interruptible
```
*One state machine per SPI unit. Only the step from "Start channel" to "Finish channel" waits for hardware.*

Sequences, jobs, channels and the common transmit function are explained in the general topic, see
[MCAL](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md). The reference package has 154 sequences on
three SPI units. Every core may ask for one. This note answers how one driver serves six cores.

#### 2. In the Reference Package

**Six C files, two with content.** `Spi.c` holds the queue and the state machine. One family file holds
the registers and the DMA settings. The other four are empty in this build: the other family,
a software SPI on the timer module, an arbiter for some devices, and a simulation for the PC.

**The queue is a linked list.** For each unit and each priority there is one anchor. A request does
this, all inside one lock:

1. Refuse the request if the sequence is still running.
2. Refuse it if a **dependent** sequence is running, one that contains the same job. The generator
   writes these lists. Here they are empty, so no sequence blocks another.
3. Mark the sequence as pending and its jobs as queued. Append it to the list of its unit and priority.
4. If the unit is idle, set the state to "check queue" and start the handler.

Step 2 protects the job. Two running sequences with the same job would share its state and its data.

**The handler always runs on the core that owns the unit.** The caller does not run it. It must
cause an interrupt there. The driver has an unusual solution: it uses the DMA channel that
normally receives data. The caller sets up a copy of **one dummy byte** and starts it by software.
When the byte is copied, the DMA raises its normal "done" interrupt, and that interrupt belongs to the
right core.

| SPI unit | Interrupt of its receive DMA channel | Handler runs on |
|---|---|---|
| A | Belongs to core 3 | Core 3 |
| B | Belongs to core 3 | Core 3 |
| C | Belongs to core 4 | Core 4 |

So the core of a unit is not an SPI setting. It follows from the DMA channel number, see
[note 09](09_dma_mpu_and_extra_drivers.md). There is a second way in the source, a software interrupt of the
operating system. It is meant for a device name that is out of date, so it is never compiled.

**The handler works until it must wait.** It is a loop. One interrupt can finish a channel, finish the
job, look into the queue and start the next job. Then the handler returns. The notification of the finished job is called
**after** the next job has been started. The bus is busy again while the user code runs. The standard
asks for this order: first schedule, then notify (SWS_SPIHandlerDriver 7.3). An option could
swap the order. It is off.

**Two rules for priority:**

- The queue with the highest priority is searched first, and this happens again after each job.
- A sequence that may not be interrupted keeps the priority of its first job and does not
  go back to the queue until its last job is done.

Jobs of one sequence may use different units. After each job the driver looks up the unit of the next
job and moves the sequence to that unit's list.

**Start-up is different.** Queue and DMA interrupt work only after the switch to interrupt mode. Before
that, requests are sent synchronously: the caller waits for the end. The lock is different too. After
start-up, the driver uses the common lock of the basic software. Before that, all cores initialise at
the same time, and synchronous transfers can be long. The project therefore wrote a special version: a shared word stores which core owns
SPI and how often it has entered. The common lock is held only for a moment to change this
word. Other cores wait until the owner has left. When the state manager reports that
init is done, it waits until the word is zero and switches to the simple version.

![A transfer request crosses to the core that owns the SPI unit: queue, dummy byte, interrupt, transfer.](assets/06_spi-start-on-another-core.svg)

*The caller only writes the queue and moves one byte. Everything else happens on the owner core.*

#### 3. Worked Example

Unit A is idle. Sequence S has three jobs of 40 µs with priority 0. Sequence T has one job of 32 µs
with priority 1. Core 1 requests S at 0 µs. Core 4 requests T at 50 µs. The run time of the handler is left out.

| Time | Core 3 (handler) | Bus |
|---|---|---|
| 0 µs | Dummy byte interrupt: finds S, starts S1 | S1 |
| 40 µs | S1 done, queue: only S, starts S2 | S2 |
| 50 µs | Nothing. Core 4 only appends T, the unit is not idle. | S2 |
| 80 µs | S2 done, queue: T is first, starts T | T |
| 112 µs | T done, starts S3 | S3 |
| 152 µs | S3 done, queue empty, unit idle | Free |

T waits $80 - 50 = 30$ µs and is finished 62 µs after its request.

Now let S be not interruptible. S3 runs from 80 to 120 µs, and T from 120 to 152 µs. T is finished
102 µs after its request. The end of all work is the same, 152 µs. Only the order changes.

The longest wait of a high-priority sequence is therefore the longest **job** if all others can be
interrupted. It is the longest **sequence** if they cannot. That is why only few
sequences should be not interruptible. In this build it is three of 154.

#### 4. Elsewhere

Another design gives each SPI unit to one core, and only software on that core may use it. No
cross-core start is needed, and no lock. Other cores send a message to the owner. This is
easier to analyse, but the message costs time.

Operating systems for larger processors use a worker thread per bus. A request goes into a queue
and wakes the thread. The idea is the same as here. The DMA interrupt takes the place of the wake-up.

**Related**
- [09 · DMA, MPU and extra drivers](09_dma_mpu_and_extra_drivers.md)
- [Cross-core communication](../../../10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)
- [Start-up and shutdown](../../../08_Startup-and-Shutdown/README.md)
- [I/O services](../../11_IO-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
