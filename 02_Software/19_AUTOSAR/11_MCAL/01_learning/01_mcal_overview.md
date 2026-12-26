---
id: ar-mcal-n-01-mcal-overview
title: MCAL overview
kind: concept
packages: [Mcal, configuration_output]
sources:
  spec:
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "pages 94ju6, oiu42, swr42, 21112, a6ztr" }
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3.5, 7.3.6" }
  code:
    - { package: Mcal, path: "Mcal" }
    - { package: NeoConf, path: "NeoConf/Mcal" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
status: reviewed
---

# Cornell Notes

## Topic: MCAL overview

### Cue Column
- What does the MCAL hide, and from whom?
- How do you see which drivers a build really uses?
- When does a job go to a vendor extension driver?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  U["ECU abstraction<br/>IoHwAb, CanIf, WdgIf, Fee"] --> IO["I/O drivers<br/>Port, Dio, Adc, Pwm, Icu"]
  U --> COM["Communication drivers<br/>Spi, Can, Lin, Fr"]
  U --> MC["Microcontroller drivers<br/>Mcu, Gpt, Wdg"]
  U --> MEM["Memory drivers<br/>Fls"]
  IO --> HW["Microcontroller peripherals"]
  COM --> HW
  MC --> HW
  MEM --> HW
  CDD["Complex drivers"] --> HW
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  classDef cdd fill:#fff3b0
  class U ecu
  class IO,COM,MC,MEM mcal
  class CDD cdd
```
*Four of the driver groups, seen from above. Complex drivers stand beside the MCAL and may touch the hardware directly.*

The **microcontroller abstraction layer** (MCAL) is the lowest software layer. Its drivers
access the on-chip peripherals. The layers above call a standard API and do not depend on the
microcontroller (EXP_LayeredSoftwareArchitecture, page 94ju6). Change the chip and, ideally,
only the MCAL and its configuration change.

The standard sorts the drivers into groups (page oiu42):

| Group | Typical drivers | Job |
|---|---|---|
| Microcontroller | Mcu, Gpt, Wdg, core test | Clock, reset, timers, supervision |
| I/O | Port, Dio, Adc, Pwm, Icu, Ocu | Pins and signals |
| Communication | Spi, Can, Lin, Fr, Eth | On-board and vehicle buses |
| Memory | Fls, Eep | Non-volatile memory |
| Crypto and wireless | Crypto driver, wireless drivers | On-chip crypto units, radio links |

Two rules help when you read real code:

1. **The MCAL has no sideways calls.** One MCAL driver should not call another. Configurable
   notifications are the exception (page a6ztr).
2. **Special functions go to a complex driver.** Injection control and position detection are
   the standard's own examples (page 21112). They need tight timing or unusual peripherals.

A driver has two parts: fixed code, and a generated configuration. The configuration decides
which channels exist. A driver in the source tree is therefore not proof that the ECU uses it.

#### 2. In the Reference Package

The `Mcal` folder holds nine standard drivers. Each one has a generated part in `_neoout`: a configuration
header, tables and mostly a text report. This part answers the question whether a project uses the driver.

The last column shows an **invented** project, a small electric drive. The later notes use it again.

| Standard driver | What its configuration lists | In the invented drive |
|---|---|---|
| Adc | Signals and groups | 15 signals in 4 groups |
| Dio | Channels with a name | A few inputs and outputs |
| Icu | Measured inputs | 3 channels |
| Mcu | Clock values | One clock tree |
| Port | Function and electrical settings of each pin | One entry per pin signal |
| Pwm | Output signals | 14 channels |
| Spi | Channels, jobs and sequences | 2 units |
| Wdg | Instances | One per core, see [note 06](06_watchdog_driver.md) |
| Gpt | Timer channels | None. The operating system gives the time events. |

The last row is normal. A driver can lie in the source tree without a configuration. Its C files then give empty
objects. So do not trust the folder list. Look for the "is configured" switch in the generated header, then for
the objects in the linker map.

Beside the standard drivers are the vendor extension folders. Most of them hold a driver. One, `neo_Reg`, holds
only register headers, and `neo_IoMcuSpi` holds only a parameter definition.

They answer the main question of this topic: who does the job that no standard driver does?

| Job | Driver |
|---|---|
| Run the large timer module, which many drivers share | `neo_Gtm` |
| Move data without the CPU | `neo_Dma` |
| Sample fast signals with a delta-sigma converter | `neo_AdcDs` |
| Send commands to power-stage chips over a fast serial link | `neo_Msc` |
| Route hardware errors to a reaction | `neo_Emm` |
| Set up memory protection | `neo_Mpu` |
| Connect Adc, Dio, Icu and Pwm to the I/O services above | `neo_IoMcuAdc`, `neo_IoMcuDio`, `neo_IoMcuIcu`, `neo_IoMcuPwm` |

Some standard names hide vendor work. `Pwm` and `Icu` have standard APIs, but their code calls
`neo_Gtm`. `Spi` and `Adc` call `neo_Dma`. These are sideways calls inside the MCAL, which
the layered architecture does not want. The reason is practical: one timer module serves many
drivers, so one owner must share it out.

The start-up order differs from the standard's recommendation too:

| | R19-11 (SWS_ECUStateManager 7.3.5) | Reference package |
|---|---|---|
| First driver after Det | Mcu, in the recommended list | `neo_Gtm_Init`; Mcu follows after Spi and Adc |
| Why it works | Mcu normally sets the clocks | The boot control has already set them |

The standard calls its order a recommendation, so this is allowed.

#### 3. Worked Example

When may core 1 send its first SPI command to an external chip? Follow
`EcuM_AL_DriverInitOne` in `_neoout/EcuM_Cfg_Startup.c`.

1. Core 0 calls `neo_Dma_Init`, then `Spi_Init`. The SPI units are ready. The DMA channels are
   for later: before the OS runs, the CPU moves the SPI data itself.
2. The pins are not ready yet. A transfer now would not reach the chip.
3. Core 0 calls `Port_Init`. The SPI pins are now connected to the SPI units.
4. Core 0 initialises Dio, Pwm and Icu. Then it sets wait point 1.
5. Core 1 has been waiting for point 1. Now it starts the drivers of the SPI chips.

Chips on the fast serial link are a different case. They do not need SPI, so core 0 can prepare them as
soon as `Port_Init` is done.

Two MCAL drivers must be ready before the first SPI chip can answer: Spi and Port. Dma joins when
the driver changes to queued transfers. Without the wait point, core 1 could run ahead and read
nonsense from the bus.

#### 4. Elsewhere

A small body controller often needs no vendor extensions. Gpt drives the timers, Icu
measures inputs, and Mcu sets the clocks during init block I. The alternative for
special peripherals is a complex driver outside the MCAL folder. The function is the same. The
difference is that the integrator, not the chip supplier, then owns the code.

**Related**
- [02 · MCU port DIO](02_mcu_port_dio.md)
- [07 · Flash and other drivers](07_flash_and_other_drivers.md)
- [Layers and module groups](../../01_Layered-Architecture/01_learning/02_layers_and_module_groups.md)
- [State manager init lists](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md)
- [MCAL in the ECU architecture](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/10_MCAL/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
