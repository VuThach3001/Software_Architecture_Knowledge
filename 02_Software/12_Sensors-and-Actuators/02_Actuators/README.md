# Actuators

> ⬜ Optional · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
From a requested physical value to a driven output and its diagnosis.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ DC Motor Speed Controller PWM With Potentiometer Using STM32](https://www.youtube.com/watch?v=8QpegVuV_AQ)
  - [🎞️ Electronic Basics #25: Servos and how to use them](https://youtu.be/J8atdmEqZsc?si=bH_xoIwnAsNU5_lD)
  - [🎞️ Electronic Basics #24: Stepper Motors and how to use them](https://youtu.be/bkqoKWP4Oy4?si=kvhwykmFZ0UnLDJ7)
  - [🎞️ Electronic Basics #18: DC & Brushless DC Motor + ESC](https://youtu.be/UteZJ_7C4Mg?si=uADPmCaucyWXd8Xe)
- 📝 Articles:
  - [📝 Adafruit Motor Selection Guide](https://learn.adafruit.com/adafruit-motor-selection-guide)
  - [📝 All About Stepper Motors](https://learn.adafruit.com/all-about-stepper-motors)
  - [📝 Using Servos With CircuitPython and Arduino](https://learn.adafruit.com/using-servos-with-circuitpython)
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Actuator types
- Power stages
- Output diagnosis
- External driver chips

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Actuator drive and diagnosis | `01_learning/01_actuator_drive_and_diagnosis.md` | planned |
| 02 | Power stages and external drivers | `01_learning/02_power_stages_and_external_drivers.md` | planned |

## In the Reference Package
- Actuator devices are in device encapsulation; power stages are driven by external IO chips (`NeoIoExtDev`) and complex drivers such as `NeoInjVlv`.
- Package pages: [NeoIoExtDev](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/13_IO-Services/), [NeoInjVlv](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/10_Complex-Drivers/), [NeoDELib](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/08_Device-Encapsulation/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
