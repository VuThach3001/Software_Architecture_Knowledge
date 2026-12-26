# MCAL

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The microcontroller abstraction layer: one driver per peripheral with a standardised API.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ AUTOSAR Basics | AUTOSAR Tutorial | Architecture | Automotive](https://www.youtube.com/watch?v=7b5BY1IAfwY)
  - [🎞️ Introduction to AUTOSAR](https://www.youtube.com/watch?v=NfZI8wvgZPo)
  - [🎞️ Udemy - Autosar Architecture (Learn from Scratch with Demo)](https://www.udemy.com/course/autosar-architecture/)
- 📝 Articles:
  - [📝 OSEK OS Overview](https://www.autosartoday.com/posts/osek_os_overview)
- 🔗 Links:
  - [🔗 AUTOSAR Standards](https://www.autosar.org/standards)
  - [💎 🔗 OSEK/VDX Operating System Specification 2.2.3](https://www.osek-vdx.org/mirror/os223.pdf)
  - [💎 🔗 OSEK/VDX OIL (OSEK Implementation Language) Specification 2.4.1](https://www.osek-vdx.org/mirror/oil241.pdf)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_MCUDriver.pdf` — MCAL (R19-11)
  - `AUTOSAR_SWS_PortDriver.pdf` — IO (R19-11)
  - `AUTOSAR_SWS_DIODriver.pdf` — IO (R19-11)
  - `AUTOSAR_SWS_ADCDriver.pdf` — IO (R19-11)
  - `AUTOSAR_SWS_GPTDriver.pdf` — MCAL (R19-11)
  - `AUTOSAR_SWS_ICUDriver.pdf` — IO (R19-11)
  - `AUTOSAR_SWS_PWMDriver.pdf` — IO (R19-11)
  - `AUTOSAR_SWS_SPIHandlerDriver.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_WatchdogDriver.pdf` — Safety (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- MCAL overview
- Mcu, Port, Dio
- Adc
- Gpt, Icu, Pwm
- Spi handler/driver
- Watchdog driver
- Flash and other drivers

## Map
```mermaid
flowchart TB
  A["01 · MCAL overview<br/>Which drivers does a build use?"] --> B["02 · Mcu, Port, Dio<br/>Clock and pins first"]
  B --> C["03 · Adc<br/>From voltage to number"]
  B --> D["04 · Gpt, Icu, Pwm<br/>Time in, time out"]
  B --> E["05 · Spi<br/>Talk to chips on the board"]
  B --> F["06 · Wdg<br/>Reset when the software hangs"]
  D -->|"triggers"| C
  D -->|"pin interrupt"| E
  A --> G["07 · Fls and the others<br/>Drivers beside their stack"]
  classDef mcal fill:#ffd6d6,color:#512321
  class A,B,C,D,E,F,G mcal
```
*Read 01 and 02 first. The timer note then explains what starts a conversion and an SPI transfer.*

## Notes
Each note has seven practice items in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [MCAL overview](01_learning/01_mcal_overview.md) · [practice](04_practice/01_mcal_overview.toml) | `01_learning/01_mcal_overview.md` | reviewed |
| 02 | [MCU port DIO](01_learning/02_mcu_port_dio.md) · [practice](04_practice/02_mcu_port_dio.toml) | `01_learning/02_mcu_port_dio.md` | reviewed |
| 03 | [ADC](01_learning/03_adc.md) · [practice](04_practice/03_adc.toml) | `01_learning/03_adc.md` | reviewed |
| 04 | [GPT ICU PWM](01_learning/04_gpt_icu_pwm.md) · [practice](04_practice/04_gpt_icu_pwm.toml) | `01_learning/04_gpt_icu_pwm.md` | reviewed |
| 05 | [SPI handler driver](01_learning/05_spi_handler_driver.md) · [practice](04_practice/05_spi_handler_driver.toml) | `01_learning/05_spi_handler_driver.md` | reviewed |
| 06 | [Watchdog driver](01_learning/06_watchdog_driver.md) · [practice](04_practice/06_watchdog_driver.toml) | `01_learning/06_watchdog_driver.md` | reviewed |
| 07 | [Flash and other drivers](01_learning/07_flash_and_other_drivers.md) · [practice](04_practice/07_flash_and_other_drivers.toml) | `01_learning/07_flash_and_other_drivers.md` | reviewed |

## In the Reference Package
- `Mcal` (standard drivers plus vendor extensions `neo_*`).
- Package pages: [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
