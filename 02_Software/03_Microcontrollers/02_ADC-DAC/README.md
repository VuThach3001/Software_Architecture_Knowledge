# ADC / DAC

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
Analogue input: groups of channels converted on triggers, results buffered and consumed by IO services.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ How Do ADCs Work? - The Learning Circuit](https://www.youtube.com/watch?v=g4BvbAKNQ90)
  - [🎞️ Tutorial 13: ADC in STM32F4](https://youtu.be/vIlG_i3GqeU)
  - [🎞️ Tutorial 14: ADC by Polling](https://www.youtube.com/watch?v=uUi6JyUuEJA)
  - [🎞️ How Do DACs Work? - The Learning Circuit](https://www.youtube.com/watch?v=YAxrmoVtEtE)
  - [🎞️ DAC in STM32 || Sine wave || HAL || CubeIDE](https://www.youtube.com/watch?v=6Z1L6ox63j0)
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_ADCDriver.pdf` — IO (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- SAR converter basics
- Groups, triggers and conversion modes
- Result buffers and notifications
- Conversion timing and accuracy

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | ADC groups and triggers | `01_learning/01_adc_groups_and_triggers.md` | planned |
| 02 | ADC driver in the package | `01_learning/02_adc_driver_in_the_package.md` | planned |

## In the Reference Package
- `Mcal/Adc`: static driver code plus a Java generator with FreeMarker templates (`Adc_Cfg_h.ftl`, `Adc_PBcfg_c.ftl`).
- IO signal services in `NeoIoSrv` turn raw results into signals.
- Package pages: [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/), [NeoIoSrv](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/13_IO-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
