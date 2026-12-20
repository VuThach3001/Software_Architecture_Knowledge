# MCAL

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The MCAL package: driver file pattern and device variants, Mcu/Port/Dio, Adc, Gpt/Icu/Pwm, Spi, watchdog, the generic timer module, DMA, MPU and the other extensions, and the port pin maps.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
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

## Key Concepts
- Package tour
- Driver file pattern and device variants
- Mcu, Port, Dio
- Adc
- Gpt, Icu, Pwm
- Spi
- Watchdog driver
- Generic timer module driver
- DMA, MPU and extra drivers
- Port pin maps

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | MCAL package tour | `01_learning/01_mcal_package_tour.md` | planned |
| 02 | Driver file pattern and device variants | `01_learning/02_driver_file_pattern_and_device_variants.md` | planned |
| 03 | MCU port DIO | `01_learning/03_mcu_port_dio.md` | planned |
| 04 | ADC | `01_learning/04_adc.md` | planned |
| 05 | GPT ICU PWM | `01_learning/05_gpt_icu_pwm.md` | planned |
| 06 | SPI | `01_learning/06_spi.md` | planned |
| 07 | Watchdog driver | `01_learning/07_watchdog_driver.md` | planned |
| 08 | Generic timer module driver | `01_learning/08_generic_timer_module_driver.md` | planned |
| 09 | DMA MPU and extra drivers | `01_learning/09_dma_mpu_and_extra_drivers.md` | planned |
| 10 | Port pin maps | `01_learning/10_port_pin_maps.md` | planned |

## In the Reference Package
- `Mcal`: Adc, Dio, Gpt, Icu, Mcu, Port, Pwm, Spi, Wdg plus `neo_Gtm`, `neo_Dma`, `neo_Mpu`, `neo_Emm`, `neo_Msc`, `neo_C2c`, `neo_I2C`, `neo_Reg`; code for two microcontroller families.
- Package pages: [Mcal](../../18_Package-Atlas/09_MCAL/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
