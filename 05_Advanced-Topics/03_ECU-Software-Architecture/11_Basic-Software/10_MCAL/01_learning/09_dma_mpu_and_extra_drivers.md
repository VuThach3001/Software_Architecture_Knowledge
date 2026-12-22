---
id: ecu-bsw-mcal-n-09-dma-mpu-and-extra-drivers
title: DMA MPU and extra drivers
kind: concept
packages: [Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.1.12, 7.1.17" }
  code:
    - { package: Mcal, path: "Mcal/neo_Dma" }
    - { package: Mcal, path: "Mcal/neo_Mpu" }
    - { package: Mcal, path: "Mcal/neo_Msc" }
    - { package: NeoConf, path: "NeoConf/Mcal" }
    - { package: configuration_output, path: "_neoout/neo_Dma_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neo_Dma_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Isr_Cfg.c" }
status: draft
---

# Cornell Notes

## Topic: DMA MPU and extra drivers

### Cue Column
- Who decides on which core a DMA transfer ends?
- Why must a DMA channel be chosen together with the core that uses the data?
- Which drivers wait for each other because they share a lock?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  R["Request from<br/>a peripheral"] --> C["DMA channel"]
  C -->|"copies data"| M["RAM buffer"]
  C -->|"done"| G["Group of<br/>8 channels"]
  G -->|"one interrupt"| K["One core"]
  K --> F["Function of<br/>the user"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef os fill:#e0e0e0,color:#222222
  class C,G mcal
  class K os
```
*The channel number fixes the group, and the group fixes the core.*

**DMA** (direct memory access) copies data without the CPU. AUTOSAR R19-11 has no DMA driver. Its
general rules only warn that a register may have one master at a time in systems with several
cores and DMA (SWS_BSWGeneral 7.1.17). The supplier fills the gap with `neo_Dma`. The other extra
drivers in this note fill similar gaps. See [note 01](01_mcal_package_tour.md) for the full list.

#### 2. In the Reference Package

**`neo_Dma` gives out channels.** The hardware has several DMA modules with many channels each. The build
uses 22 channels. As with the timer module, a user asks for a channel by name in
its own values file. The generated table holds for each name:

- the module and the channel number,
- the trigger source, which is a peripheral or none,
- a function to call at the end, or a null pointer,
- a linked channel that starts when this one is done.

Twelve of the 22 names have a function. The others need none, for example the three send channels of SPI.
The receive channel ends later, so its interrupt is enough. Exactly one channel uses the link: a
pressure value arrives, and a second channel then copies an angle stamp from the timer module. No
software runs between the two.

**Eight channels share one interrupt.** The operating system knows interrupts for groups, not for
channels. The handler of a group looks at its eight channels in order. For each channel with a
function it checks the interrupt request flag, clears it and calls the function. A user can also attach
its own handler to the group interrupt. Both pump drivers do this.

**The group decides the core:**

| Core | Groups with an interrupt | Channels in use there | Users |
|---|---|---|---|
| 2 | 4 | 1 | Pump current |
| 3 | 6 | 12 | SPI units A and B, combustion pressure, one injector buffer, second pump, valve voltage |
| 4 | 2 | 6 | SPI unit C, four injector buffers |
| None | | 3 | Voltages that are read without an interrupt |

Twelve group interrupts are installed. Four of them serve groups without a configured channel. They are
prepared, but nothing raises them.

The table shows a side effect. The five injector buffers belong to one function and use one DMA module.
But the first has channel 7 and the others 9, 11, 13 and 15. Channel 7 is in group 0, the rest are in group 1. So one buffer is
handled on core 3 and four on core 4. A user who shares data between the five handlers
must think of two cores.

**Locks: who waits for whom?** Each driver has its lock functions in `NeoConf`. The project chooses the
kind. The standard calls such a protected part an **exclusive area** (SWS_BSWGeneral 7.1.12):

| Lock | Drivers |
|---|---|
| Common lock of the basic software | Adc, Icu, Mcu, Pwm, Spi, `neo_AdcDs`, `neo_Gtm` |
| Lock of its own | Port, `neo_Msc` |
| Interrupts of the own core off | Short parts of Adc, Pwm and Icu |
| None | Dio |

The table lists only the drivers for clock, timers, input and output.

A core that holds the common lock stops all others that want it, also for a different driver. A
long section in one driver is then a delay for all. This is a reason to keep these sections to a
few register accesses, and to give frequent users their own lock.

**`neo_Mpu` is generated code.** A **memory protection unit** checks each access against a list of
allowed address ranges. The lists depend on the linker areas of this project, so the generator
writes complete C functions for them. The hand-written part is small: 1,264 bytes against 21,816 bytes of
generated code. How the operating system switches these lists between tasks is a topic of
[OS and scheduling](../../../09_OS-and-Scheduling/README.md).

**`neo_Msc` drives the serial link to the power stages.** It samples timer outputs in hardware and
also sends commands. Its state is 5,119 bytes. Most of it lies in RAM close to core 3, because its
interrupts run there. It follows the file pattern of [note 02](02_driver_file_pattern_and_device_variants.md).

**Some extra drivers are present but not configured,** for example `neo_I2C` and `neo_Dfa`. The generator still
writes a header and a report for them. The header lacks the "is configured" switch, so all C files of
these drivers stay empty.

#### 3. Worked Example

**A new device needs a DMA channel. Its data is used on core 4. Which channel do you take?**

1. The group is the channel number divided by eight, without the rest. Channel 21 is in group 2, because
   $21 = 2 \times 8 + 5$.
2. Core 4 owns two groups in two different modules: channels 8 to 15 in one, channels 0 to 7 in the other.
3. In the first group the channels 9, 11, 13 and 15 are taken. Free are 8, 10, 12 and 14.
4. In the second group the channels 1 and 2 are taken. Free are 0, 3, 4, 5, 6 and 7.
5. That makes $4 + 6 = 10$ candidates. The trigger of the device must also be connected to the module.
   This is a question for the chip manual.

What happens with a channel from a group of core 2 instead? The transfer works, and the data is correct.
But the interrupt arrives on core 2. The handler must then wake a task on core 4, or
the user needs a lock. Nothing fails in a simple test. The design is only slower and harder to
analyse.

#### 4. Elsewhere

On many microcontrollers each DMA channel has its own interrupt. The core can then be chosen per channel, and
channel numbers do not matter. The price is a larger interrupt table.

Some projects have no DMA driver at all. Each driver programs its own channels directly, and a
table in a document says who owns what. This works for a small team. A generator that stops the
build on a conflict is safer when many teams add channels.

**Related**
- [06 · SPI](06_spi.md)
- [08 · Generic timer module driver](08_generic_timer_module_driver.md)
- [OS applications per core](../../../09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md)
- [DMA hardware](../../../../../02_Software/03_Microcontrollers/07_DMA/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
