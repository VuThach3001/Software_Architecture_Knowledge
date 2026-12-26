---
id: ecu-bsw-other-buses-n-05-serial-links-to-companion-chips
title: Serial links to companion chips
kind: concept
packages: [Mcal, NeoIoExtDev, NeoOs, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_SPIHandlerDriver, section: "7.2.3" }
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5, 7.5" }
  code:
    - { package: configuration_output, path: "_neoout/neo_Msc_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_Msc_Cfg.h" }
    - { package: Mcal, path: "Mcal/neo_Msc/neo_Msc_Transmit.c" }
    - { package: Mcal, path: "Mcal/neo_Msc/neo_Msc_Hndlr.c" }
    - { package: Mcal, path: "Mcal/neo_Msc/neo_Msc_St_Msc.c" }
    - { package: Mcal, path: "Mcal/neo_C2c/neo_C2c_Types.h" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Isr_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: Serial links to companion chips

### Cue Column
- How do you see which links to other chips are really in a program?
- What is the difference between a signal and a command?
- What happens between a request and its answer?
- Which command goes first when several wait?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  P["Timer outputs and port bits"] -->|"signals, no software per change"| M["Microsecond channel<br/>neo_Msc"]
  C["Chip driver in NeoIoExtDev"] -->|"commands, queued"| M
  C2["Chip driver in NeoIoExtDev"] -->|"jobs and sequences"| S["SPI"]
  M --> X["Power-stage chips"]
  S --> Y["Other companion chips"]
  Z["Chip-to-chip link<br/>neo_C2c"] -.->|"option"| N["Second controller"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef cdd fill:#fff3b0,color:#443a10
  classDef off fill:#eeeeee,color:#555555
  class P,M,S mcal
  class C,C2 cdd
  class Z,N off
```
*Three links with different jobs. A project uses the ones that its board needs.*

An ECU is more than one chip. Power stages, supplies and sensor interfaces are **companion chips** around the
microcontroller. They need settings, they report faults, and some of them switch loads on command.

AUTOSAR standardises one such link: SPI. Its asynchronous level lets a caller continue while the
transfer runs, and it sends the job with the highest priority first. Every other link needs a
complex driver or a vendor driver inside the MCAL.

The general topic [MCAL](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md) covers SPI and the
timing of the microsecond channel. This note follows a command through the package.

#### 2. In the Reference Package

##### Which links does a program contain?

| Link | Driver | Typical use |
|---|---|---|
| SPI | `Spi`, a standard driver | Settings and measured values of many kinds of chips |
| Microsecond channel | `neo_Msc`, a vendor driver | Power stages with many switched loads |
| Chip-to-chip link | `neo_C2c`, a vendor driver | A second controller that needs direct access to memory |

The types of `neo_C2c` show what it can do: single reads and
writes, a write stream, a slow and a fast speed, and queues with four priorities. **A folder does not prove
that a feature is used.** Two other places give the answer:

1. **The generated configuration.** The header has a switch "is configured", and the report lists units and chips. In a
   project without this link the report has no entries.
2. **The linker map.** If the driver is in use, its functions have an address there. An empty object leaves no symbol.

The same check works for every other driver of the MCAL, for example the one for I²C.

##### Signals and commands

The microsecond channel carries two kinds of traffic on the same wires. The counts are **invented**. They belong to a small
electric drive with two power-stage chips.

| | Signals | Commands |
|---|---|---|
| Purpose | Switch a load on and off | Write settings, read faults |
| Count (invented) | 10 bits: 8 from timer outputs, 2 from port bits | 40 entries |
| Who starts a transfer | The hardware, again and again | Software, one by one |
| Answer from the chip | None | For 12 entries, on the return line |

The timer never needs a pin for a signal. Its output level becomes one bit of the data frame, and the
chip at the other end switches the load.

Each command entry has a fixed value or start
value, a target chip, a priority and a number of expected answer words. An entry that expects an
answer has its own buffer, so two different commands never overwrite each other's answer.

##### The way of one command

```mermaid
sequenceDiagram
  participant P as Chip driver in its task
  participant Q as Command queue
  participant H as Handler in the interrupt
  participant X as Companion chip
  P->>Q: neo_Msc_Transmit
  Q-->>P: E_OK, only accepted
  Q->>H: interrupt, if the handler was idle
  H->>X: command frame
  X-->>H: answer words
  H->>H: check, store result, next command
  Note over P: next run of the driver process
  P->>H: neo_Msc_GetCmdResult and neo_Msc_GetUsBuf
```
*Request and result are in different runs of the chip driver. E_OK does not mean that the chip has answered.*

Each unit has a small state machine with four working states: idle, look into the queue, evaluate the answer,
complete the command. It runs in the interrupt of the unit, on one core.

- If the handler is idle, a new request triggers the interrupt by software.
- If it is busy, the request only joins the queue. The handler finds it later without a new trigger.
- A command that is still waiting or running cannot be requested again. The call returns `E_NOT_OK`.
- A command with an answer ends when the answer interrupt arrives. A command without one ends after a
  short fixed wait.
- After completion the handler calls the callback of the command, if one is configured.

The caller can be on any core. The queue is protected by a lock, and all register access for running
commands stays in one place.

##### Priorities

Each unit has four queues, one per priority. Inside a queue the order is first in, first out. The
handler always takes the highest priority that has an entry. A command on the wire is never interrupted.

| Priority | Commands (invented) |
|---|---|
| 0, lowest | 34 |
| 1 | 5 |
| 2 | 0 |
| 3, highest | 1 |

This is a typical distribution. Most commands share one level. The few higher ones pass them when several commands wait.

##### The rhythm of the chip drivers

The drivers in `NeoIoExtDev` run in periodic tasks. The schedule report shows which ones. A typical run has three parts: check the
state of the last read commands, evaluate the fault bits, request the next read. The fault information
is therefore about one period old. This is fine for a diagnosis that needs several confirmations anyway.

At shutdown the driver changes to a synchronous mode. The transmit call then waits for the end of the
transfer, because interrupts can no longer be expected.

#### 3. Worked Example

How long does a command wait? Use invented times: a command with an answer takes 60 µs, a command
without one takes 5 µs. The handler is busy with command R0 (priority 0, with answer), which started at
0 µs. These requests arrive:

| Request | Time | Priority | Answer |
|---|---|---|---|
| R1 | 10 µs | 0 | Yes |
| R2 | 20 µs | 0 | Yes |
| W | 30 µs | 1 | No |

The handler works like this:

1. R0 ends at 60 µs. The queues hold R1 and R2 at priority 0 and W at priority 1.
2. W goes first. It ends at 65 µs.
3. R1 runs from 65 to 125 µs.
4. R2 runs from 125 to 185 µs.

W waited $60 - 30 = 30$ µs, although it came last. Without priorities it would have started at 180 µs
and waited 150 µs. But 30 µs could not be avoided: the running command always ends first.

Now the caller. Its process runs every 20 ms (invented) and requested R2 at 20 µs. The answer is there at 185 µs. The
process reads it in its next run, almost 20 ms later. A faster link would hardly make the diagnosis faster. A
shorter task period would.

#### 4. Elsewhere

Many ECUs use only SPI for companion chips and give each switching signal its own pin. This is easy to
measure with an oscilloscope and uses only standard drivers. It needs more pins and more wires on the board.

A chip-to-chip link is useful when a second controller or a signal processor must read the
memory of the first one directly. The two chips then share data without a message protocol, and the
access rights need careful planning.

**Related**
- [04 · SENT stack](04_sent_stack.md)
- [MCAL in general](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md)
- [Complex drivers](../../12_Complex-Drivers/README.md)
- [Package page: Mcal](../../../18_Package-Atlas/09_MCAL/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
