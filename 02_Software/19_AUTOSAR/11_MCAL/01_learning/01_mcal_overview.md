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
    - { package: configuration_output, path: "_neoout/Gpt_Report.txt" }
    - { package: configuration_output, path: "_neoout/Icu_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_AdcDs_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_Msc_Report.txt" }
status: draft
---

# Cornell Notes

## Topic: MCAL overview

### Cue Column
- What does the MCAL hide, and from whom?
- Which standard drivers does this build really use?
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

The `Mcal` folder holds nine standard drivers. Eight of them are configured.

| Standard driver | Used? | Size of the configuration |
|---|---|---|
| Adc | yes | 36 signals in 5 groups |
| Dio | yes | 55 channels |
| Icu | yes, barely | 2 channels |
| Mcu | yes, thin | stores its configuration, reset services |
| Port | yes | 167 signals on 159 pins |
| Pwm | yes | 23 channels |
| Spi | yes, heavily | 154 sequences |
| Wdg | yes | 6 instances, one per core |
| Gpt | **no** | the generated files say it is not configured |

Beside them are 19 vendor extension folders. Twelve have a configuration. Five are present but not
configured, among them an I2C driver and a chip-to-chip link. One, `neo_Reg`, holds only
register headers, and `neo_IoMcuSpi` holds only a parameter definition.

The table answers the main question of this topic: who does the job that no standard driver does?

| Job | Driver |
|---|---|
| Run the large timer module: engine position, injection, relays | `neo_Gtm` |
| Move data without the CPU | `neo_Dma` |
| Sample combustion pressure at 31 kHz | `neo_AdcDs` |
| Send commands to power-stage chips over a fast serial link | `neo_Msc` |
| Route hardware errors to an interrupt, a reset or an error pin | `neo_Emm` |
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
| Gpt | In the list | Not in the list |

The standard calls its order a recommendation, so this is allowed.

#### 3. Worked Example

When may core 1 send its first SPI command to an external chip? Follow
`EcuM_AL_DriverInitOne` in `_neoout/EcuM_Cfg_Startup.c`.

1. Core 0 calls `neo_Dma_Init`, then `Spi_Init`. The SPI units are ready. The DMA channels are
   for later: before the OS runs, the CPU moves the SPI data itself.
2. The pins are not ready yet. A transfer now would not reach the chip.
3. Core 0 calls `Port_Init`. The SPI pins are now connected to the SPI units.
4. Core 0 initialises Dio, Pwm and Icu. Then it sets wait point 1.
5. Core 1 has initialised only its own watchdog. It has been waiting for point 1. Now it starts
   the drivers of the SPI chips.

Core 0 has already prepared two other chips after `Port_Init`. They hang on the fast serial link, not
on SPI.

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
