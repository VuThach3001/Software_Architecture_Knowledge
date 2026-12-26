---
id: ecu-bsw-mcal-n-08-generic-timer-module-driver
title: Generic timer module driver
kind: concept
packages: [Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.1.17" }
    - { release: R19-11, document: SWS_PWMDriver, section: "7.2" }
  code:
    - { package: Mcal, path: "Mcal/neo_Gtm" }
    - { package: NeoConf, path: "NeoConf/Mcal/neo_Gtm" }
    - { package: configuration_output, path: "_neoout/neo_Gtm_Cfg.h" }
    - { package: configuration_output, path: "_neoout/neo_Gtm_PBcfg.h" }
    - { package: configuration_output, path: "_neoout/neo_Gtm_PBcfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: Generic timer module driver

### Cue Column
- Who can use the timer module besides Pwm and Icu?
- How does a module get a timer channel without knowing the other users?
- What are the program images in the generated files?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  U["Users<br/>Pwm, Icu, complex drivers"] -->|"named request"| G["neo_Gtm generator"]
  G -->|"conflict"| E["Build stops"]
  G -->|"no conflict"| T["Channel tables,<br/>program images"]
  T --> I["neo_Gtm_Init"]
  I --> H["Timer module"]
  classDef mcal fill:#ffd6d6,color:#512321
  class G,T,I mcal
```
*Many modules want timer channels. One generator gives them out, and one function programs them.*

A **generic timer module** is a large peripheral with its own clocks, many channels and small
processors. It works on its own after it has been set up. AUTOSAR has no driver for the
whole module. The standard knows only the narrow views Gpt, Pwm and Icu. It asks every module to tolerate
that others, especially complex drivers, use the same registers (SWS_BSWGeneral 7.1.17). With so many
users that is hard. Therefore a vendor driver, `neo_Gtm`, owns the module, and the standard drivers are its clients.

#### 2. In the Reference Package

**The module has four kinds of channels:**

| Kind | Job |
|---|---|
| Input channel | Measures edges and stores time stamps |
| 16-bit output channel | Creates PWM signals with a short counter |
| 24-bit output channel | Creates long or very exact signals |
| Channel of a timer processor | Runs a small program |

**Many users share them.** The next table is an **invented** ECU for a small electric drive, the same as in
[note 04](04_adc.md):

| User (invented numbers) | Input | 16-bit out | 24-bit out | Processor |
|---|---|---|---|---|
| Pwm and Icu | 3 | 12 | 2 | 0 |
| Motor control | 2 | 0 | 10 | 8 |
| Position sensor | 3 | 0 | 1 | 2 |
| Others | 2 | 4 | 1 | 0 |
| Sum | 10 | 16 | 14 | 10 |

The standard drivers hold $3 + 12 + 2 = 17$ of the 50 channels, or 34 %. The largest user is a complex driver.
This is the typical picture: a function that must react within microseconds uses the 24-bit channels and
the processors, and AUTOSAR has no standard driver for these. Count such numbers in the generated table and
not in a text report, because a report can leave channels out.

**A request is a name in a file of the user.** Each client has a values file, usually in its own `NeoConf`
folder. There it asks for a channel, gives it a name, and sets start values and
output. The generator of `neo_Gtm` collects all of these files and checks:

- Is this channel already taken? The error message names both users.
- Do two users need the same group register while the engine runs? Setting it once at init is
  allowed for several users.

The result is an enum with one entry per name, and a table with module and channel for each entry.
C code uses the name only. A small function looks up the place at run time.

**Channels share registers in groups of eight.** Enable bits and update bits of eight channels are in
one register. Two features avoid locks here. First, the bits are two-bit commands, where 0 means "no
change", see [note 05](05_gpt_icu_pwm.md). Second, for
registers without such commands `neo_Gtm` has functions that take the common lock.

**The timer processors run programs of their own.** Each processor has several channels.
A channel is like a small thread with its own registers. It can wait for an edge or a time and then
set an output, without the CPU. The way from source to RAM:

1. The user module delivers a program for its channels.
2. During the build, a generator step assembles all programs of one processor into one image.
3. The image is written as a constant array into a C file. In flash it is only data.
4. `neo_Gtm_Init` copies each image word by word into the RAM of the timer module.
5. Two registers of each used channel get the address of its variables and of its stack. For an unused
   channel the image holds a jump to itself.

**The clock tree inside the module** gives every client a choice of ticks:

| Clock (invented) | Tick | Typical use |
|---|---|---|
| 100 MHz | 10 ns | Short periods, input measurement |
| 10 MHz | 100 ns | Common time base for time stamps |
| 2 MHz | 500 ns | Long periods, second time base |

All input stamps and compare values refer to the same time bases. That is the large advantage of one
module: a motor driver can compare an edge from the position sensor with its own output time, with no
conversion.

**Order in `neo_Gtm_Init`:** reset the module and clear its RAM, set the clocks, program all channels
from the tables, load the processors. A few channels are marked to start at once. The others
wait until `Pwm_Init` or a complex driver switches them on.

#### 3. Worked Example

**How large are the program images, and what is in them?** Take the invented project of
[note 01](01_mcal_package_tour.md), where all images together have 60,000 bytes.

1. There is one image per processor. With five processors, the average is $60{,}000 / 5 = 12{,}000$ bytes.
2. With 4 bytes per word, all images have $60{,}000 / 4 = 15{,}000$ words.
3. Assume that a count of the words shows 12,000 zeros. $12{,}000 / 15{,}000 = 80$ %.
4. So only $15{,}000 - 12{,}000 = 3{,}000$ words carry information. That is 12,000 bytes.

Why can there be so many zeros? An image starts at address 0 of the timer RAM with one jump per channel. Data
follows. The program begins only at a fixed offset. The space before it is mostly unused or starts with
zero.

A generator can compress runs of equal words. This saves flash, but the init code must unpack the data.
A plain copy needs more flash, and it is easy to compare with the source. Which one is better depends on
what the project is short of.

#### 4. Elsewhere

Other chips have several independent timers instead of one large module. Each driver can own a
timer completely. Then no central generator is needed. The limits come sooner: the timers may
have different clocks, and a trigger from one to another exists only for some pairs.

On such chips, the work of the timer processors is done by the CPU in short interrupts, or by
special hardware for motor control. Field-programmable logic is a third way, with the highest
freedom and the highest development cost.

**Related**
- [04 · ADC](04_adc.md)
- [05 · GPT ICU PWM](05_gpt_icu_pwm.md)
- [09 · DMA, MPU and extra drivers](09_dma_mpu_and_extra_drivers.md)
- [Complex drivers](../../12_Complex-Drivers/README.md)
- [Timers and counters](../../../../../02_Software/03_Microcontrollers/03_Timers-Counters/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
