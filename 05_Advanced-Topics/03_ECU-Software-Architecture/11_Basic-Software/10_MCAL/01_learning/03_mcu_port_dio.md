---
id: ecu-bsw-mcal-n-03-mcu-port-dio
title: MCU port DIO
kind: concept
packages: [Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_PortDriver, section: "7.1.2.6, 8.3.1, 8.3.5" }
    - { release: R19-11, document: SWS_DIODriver, section: "7.4.2.1, 8.3.2" }
    - { release: R19-11, document: SWS_MCUDriver, section: "8.3.1" }
  code:
    - { package: Mcal, path: "Mcal/Port" }
    - { package: Mcal, path: "Mcal/Dio" }
    - { package: Mcal, path: "Mcal/Mcu" }
    - { package: NeoConf, path: "NeoConf/Mcal/Port" }
    - { package: configuration_output, path: "_neoout/Port_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/Port_Report.txt" }
status: draft
---

# Cornell Notes

## Topic: MCU port DIO

### Cue Column
- What does the generated port table look like, and who walks through it?
- Why does Dio need no lock while `Port_SetPinMode` does?
- What does every other driver take from Mcu?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Generated port table"] --> I["Port_Init<br/>one loop"]
  I --> L["Output levels"]
  L --> P["Pin registers<br/>output still off"]
  P --> F["Pin registers<br/>final value"]
  F --> H["Callback set-up,<br/>project hook"]
  classDef mcal fill:#ffd6d6,color:#512321
  class T,I mcal
```
*Port holds the knowledge in a table. The init code is a small loop that knows no pin by name.*

Roles, start-up order and the list of pin functions are in the general topic, see
[MCAL](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md). In short: Mcu owns clocks and reset,
Port owns the function of each pin, Dio reads and writes levels.

This note looks inside: how the table is built, how each write is protected, and which parts
of Mcu the other drivers use.

#### 2. In the Reference Package

**Port: a bit map drives the loop.** The generated table has 43 entries. One entry stands for one
group of 16 neighbouring registers and holds three things: the index of the first register,
a bit map, and a short list of register values.

| Bit in the map | Meaning |
|---|---|
| 0 | The entry has a value for the output levels of this port |
| 1 to 16 | The entry has a value for pin register 0 to 15 of this group |

The loop tests one bit after the other and takes the next value for each bit that is set. Unused pins
cost one zero bit and no table space. The whole table holds 232 values:

| Kind | Count |
|---|---|
| Output level registers | 10 |
| Pin registers (function and electrical settings) | 159 |
| Input selection registers | 63 |

An **input selection register** belongs to a peripheral input, not to a pin. A receive line can
often come from several pins. The register says which one is connected. So an input needs two
settings: one at the pin and one at the peripheral. Forgetting the second is a classic mistake when
people configure pins by hand. Here the generator writes both from one signal entry.

**The order inside an entry gives clean edges.** Bit 0 comes first, so the level is ready before any
pin of this port drives. Then almost every register is written twice: first with the output
stage off, then with the final value. A change of the pin function therefore cannot
appear as a short pulse at the pin.

**After the loop come three optional hooks:** an init for pin interrupts, an init for a link between
ADC and timer, and a function that the project may fill in. Here the first one is used, for one pin
interrupt on core 0. The second is a null pointer. The third is an empty function.

**Port does not know all pins at run time.** `Port_SetPinMode` works from a second, smaller table.
It has nine entries. Eight pins have a list of allowed modes. The ninth has only a changeable
direction and no mode list. For every pin without a mode list the function reports a development error
and does nothing.

**How the three drivers protect their registers:**

| Driver | Access | Protection |
|---|---|---|
| Dio write | One store to a register that belongs to a single pin | None needed |
| `Port_SetPinMode` | Read, change some bits, write back | Port's own lock |
| Port init | Plain writes, before other cores use the pins | None |
| Mcu timer read | One instruction reads the whole counter. The code for the other family reads the halves until they match. | None needed |

The standard asks Port for atomic access and allows either atomic instructions or an exclusive area
(SWS_PortDriver 7.1.2.6). The hardware offers one register per pin, so Dio gets atomic
access for free. A pin mode is only a part of its register, so Port must lock.

Port has a lock of its own. Most other drivers share one common lock, see
[note 09](09_dma_mpu_and_extra_drivers.md). A private lock is short and has few users, so a waiting core
is served quickly. The price: the lock must not be taken twice by the same caller.

**Mcu is mostly a header.** The driver has less than 250 bytes of code. Its real product is
what other drivers include:

- frequencies as macros, so a driver can calculate its divider at compile time,
- the family, device and core count ([note 02](02_driver_file_pattern_and_device_variants.md)),
- a **free-running system timer** that every driver can read,
- macros that convert between ticks and microseconds. They stop at the largest value instead of
  wrapping around.

The timer is wider than 32 bits. Callers normally take the low 32 bits and subtract two readings.
For longer times, Mcu offers views of the same counter that leave out some low bits.

#### 3. Worked Example

**How many register writes does `Port_Init` need?**

1. Ten level registers, one write each: 10.
2. Pin and input selection registers: $159 + 63 = 222$. Two of them lie in a second register block and are
   written once. The other 220 are written twice: $2 \times 220 + 2 = 442$.
3. Total: $10 + 442 = 452$ writes, from a loop of a few lines.

**How long can you measure with the low half of the system timer?** Assume a clock of 100 MHz, so one
tick is 10 ns. This clock is invented for the example.

1. The low half overflows after $2^{32} \times 10$ ns $= 42.95$ s.
2. A driver stores the start value and later calculates `now - start` as an unsigned number.
3. This is right even if the counter overflowed once in between. Example with small numbers: start
   0xFFFFFFF0, now 0x00000010. The difference is 0x20, or 32 ticks. $32 \times 10 = 320$ ns.
4. For a wait of more than 42 s the result would be wrong. Take a view with fewer low bits. A view
   shifted by 4 bits has a tick of 160 ns and lasts 16 times longer, about 687 s.

#### 4. Elsewhere

Some chips keep all pins of a port in one output register. Then a Dio write is a
read-modify-write and needs a lock, or the chip has special **set and clear registers**: writing 1 to a
bit changes only that pin. The Dio code looks similar in all cases. The need for a lock comes from
the hardware.

Small projects often set pins with direct code, one line per pin. It is easy to follow for
ten pins. With 159 pins, a table with a generator and a report is easier to check: a hardware
engineer can compare the report with the schematic and never opens a C file.

**Related**
- [02 · Driver file pattern and device variants](02_driver_file_pattern_and_device_variants.md)
- [MCAL (general)](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md)
- [GPIO](../../../../../02_Software/03_Microcontrollers/01_GPIO/README.md)
- [I/O services](../../11_IO-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
