---
id: ecu-bsw-complex-drivers-n-06-timer-module-helper-library
title: Timer module helper library
kind: concept
packages: [NeoCDShdG, NeoInjVlv, NeoDosCpt, NeoESVlv, NeoEpm, Mcal, configuration_output]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "7.3.1, 7.5" }
  code:
    - { package: NeoCDShdG, path: "NeoCDShdG/NeoCDShdG_GTMLib" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoIVH_ProgSOIInt" }
    - { package: NeoDosCpt, path: "NeoDosCpt/NeoUDosVlv_HD" }
    - { package: NeoESVlv, path: "NeoESVlv/NeoESVPs_Hw" }
    - { package: Mcal, path: "Mcal/neo_Gtm" }
    - { package: configuration_output, path: "_neoout/neo_Gtm_PBcfg.h" }
status: draft
---

# Cornell Notes

## Topic: Timer module helper library

### Cue Column
- Which problem do all actuator drivers of this layer share?
- What is an event, and what do its two words contain?
- Who writes into the ring buffer, and who reads it?
- Why does a position need a circular counter in addition to an index?
- How can an event be changed when the hardware may already be using it?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  D["Driver on the CPU"] -->|"list of events"| B["Ring buffer<br/>in timer RAM"]
  B --> P["Small program<br/>in the timer module"]
  P -->|"next compare value"| O["Output channel"]
  O -->|"captured time and angle"| P
  P -->|"results, interrupt"| D
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef hw fill:#ffd6d6,color:#512321
  class D cdd
  class B,P,O hw
```
*The CPU writes a list and continues with other work. The program in the timer module executes it.*

A PWM output repeats the same pattern. An actuator pulse has several edges at exact times or angles, and each
pulse can have a new shape. If the CPU programmed each edge in an interrupt, it would be late when the interrupt is late.

The CPU therefore describes the whole pulse in advance as a sequence of **events**. A small programmable core inside the
timer module executes the list. Several drivers need the same thing, so it becomes a shared **helper library**.

The guideline allows direct access to microcontroller resources such as a timer (7.3.1). For a complex driver near the hardware, it adds that limits of
a layer also apply to the driver (7.5). The timer module itself and its division between
users belong to the topic [MCAL](../../10_MCAL/README.md).

#### 2. In the Reference Package

`NeoCDShdG` contains exactly one module, `NeoCDShdG_GTMLib`:

| Files | Lines | Content |
|---|---|---|
| 2 C files | 2,693 | 30 functions: 21 for outputs, 9 for inputs |
| 6 headers | 2,169 | Types, command words, inline functions |
| 2 programs for the timer core | 1,339 | One for outputs, one for inputs |
| 1 description file | 138 | Component description |

The lines are counted with comments. The two programs are written in assembly for the small core, not for the main CPU. Both halves
use the same header with constants, so they agree about the meaning of every bit.

##### Who uses it

A text search for the library name in the C files of the driver packages gives:

| Package | C files | Style |
|---|---|---|
| `NeoInjVlv` | 14 | Ring buffer, runs all the time |
| `NeoDosCpt` | 4 | Writes a complete sequence, then starts the channel |
| `NeoESVlv` | 1 | Resets the positions, writes a sequence, then starts the channel |
| `NeoEpm` | 0 | Has its own program for the timer core |

The dependency also goes the other way: the library uses `NeoEpm` to convert times to angles.

##### An event has two words

Each event has two words of 32 bits. In both, the lower 24 bits are a value and the upper 8 bits are flags.

| | Word 0 | Word 1 |
|---|---|---|
| Value | Compare time | Compare angle, or a second value |
| Flags | Compare mode, output level, absolute or relative | End of the sequence, interrupt, store captured values, execute or skip |

An event can wait for a time, for an angle, for the *first* of both or for *both*. Double modes
create two edges with one event. A special repeat event jumps back in the list: a number of times, until a time, until an angle, or without end.

##### The ring buffer

```mermaid
sequenceDiagram
  participant C as CPU
  participant R as Timer RAM
  participant P as Program in the timer module
  participant O as Output channel
  C->>R: write event words
  C->>P: move the write position
  P->>P: write position differs from read position
  P->>R: read next event
  P->>O: load compare value and level
  O->>P: match, captured time and angle
  P->>R: store captured values
  P->>C: interrupt, if requested
  P->>P: next event
```
*The write position moves last. Before that, the program does not see the new events.*

In the generated configuration, each output channel has space for **64 events** (128 words) and for 2 captured results. An input
channel has space for 64 events and 64 results.

A position consists of an **index** and a **circular counter**. The counter goes up by one each time the index starts again at 0. Without it,
"empty" and "completely full" would look the same, because in both cases the indexes are equal.

The size must be a power of two. Then a simple AND operation replaces the modulo. The library checks this at build time with a
linker trick, shown here in own code:

```c
extern unsigned char BUFFER_SIZE_IS_NOT_A_POWER_OF_TWO; /* declared, never defined */

#define IS_POWER_OF_TWO(n) (((n) != 0u) && (((n) & ((n) - 1u)) == 0u))

void Buffer_Init(void)
{
    if (!IS_POWER_OF_TWO(BUFFER_SIZE)) {
        BUFFER_SIZE_IS_NOT_A_POWER_OF_TWO = 1u;         /* linker error */
    }
}
```

With a correct size, the compiler removes the branch and nobody needs the variable. With a wrong size, the linker reports a missing symbol, and its name
explains the problem. This needs an optimizing compiler.

##### Changing an event

The injector driver sometimes must move the wake-up event that already waits in the buffer, for example when an earlier wake-up is
needed. The CPU and the timer core then want the same memory. The library solves this with a **handshake**:

1. The CPU asks the program to pause and waits for a confirmation. The waiting time is limited.
2. The program confirms, and shows the first position that is still free to change.
3. If the event is at this position or later in the list, the CPU changes it. If not, the function returns an error.
4. The CPU ends the pause.

An event can carry an *update* flag. Then the program loads it into the compare unit only shortly before it is due. So it can be
changed until almost the last moment.

##### The input side

The input program works in the same way. An event says for which edge it waits and how long. The results contain time, angle, the
edge and a time-out flag. The injector driver uses it to read back its own pulse.

#### 3. Worked Example

We program the pulse from [note 03](03_injector_valve_driver.md): on at 6.500 ms, off at 7.300 ms. **Invented:** one tick is 0.5 µs, and the timer
shows 16,770,000 at t = 0.

The timer value has 24 bits, so it starts again at 0 after $2^{24} = 16\,777\,216$ ticks, about 8.39 s.

| Edge | Ticks after t = 0 | Sum | Compare value (24 bits) |
|---|---|---|---|
| On | 6.5 / 0.0005 = 13,000 | 16,783,000 | 5,784 |
| Off | 7.3 / 0.0005 = 14,600 | 16,784,600 | 7,384 |

The compare value is smaller than the current time value at t = 0, but this is correct. The difference 7,384 − 5,784 = 1,600 ticks is still 0.8 ms.

**Two events.** Each has the mode "time" and absolute values:

| Event | Word 0 | Word 1 |
|---|---|---|
| 1 | Time, 5,784, level on | Go on |
| 2 | Time, 7,384, level off | Last event of the pulse |

**Ring buffer.** Suppose the write index is 63, the last one, and the circular counter is 4.

1. Event 1 goes to index 63.
2. Event 2 goes to (63 + 1) AND 63 = 0.
3. New position: index (63 + 2) AND 63 = 1, circular counter 5.

**Is there enough time?** The driver writes at t = 5.03 ms. The timer value is 16,770,000 + 10,060 = 16,780,060, or 2,844 after the overflow.
Until the first edge there are 5,784 − 2,844 = 2,940 ticks = 1.47 ms.

#### 4. Elsewhere

| Way | Good | Weak |
|---|---|---|
| Event list and program in the timer (reference package) | Exact, little CPU load, very flexible | Assembly code for a special core, tied to this kind of timer |
| Standard PWM and GPT drivers | Portable | No angle, no free sequences |
| Timer with DMA | No special program, exact edges in time | Only a simple list, conditions such as "time or angle" are not possible |

The effort is worth it only if several drivers share the library, as they do here.

**Related**
- [03 · Injector valve driver](03_injector_valve_driver.md)
- [04 · Dosing components](04_dosing_components.md)
- [05 · Solenoid valve adaptation](05_solenoid_valve_adaptation.md)
- [IO hardware abstraction and complex drivers](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
