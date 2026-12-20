# PWM

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
Pulse-width modulation to drive valves, heaters and motors.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ What is PWM?](https://www.youtube.com/watch?v=B_Ysdv1xRbA)
  - [🎞️ STM32 Guide #3: PWM + Timers](https://www.youtube.com/watch?v=AjN58ceQaF4)
- 📝 Articles:
  - [📝 Pulse-width Modulation (PWM) Timers in Microcontrollers](https://www.allaboutcircuits.com/technical-articles/introduction-to-microcontroller-timers-pwm-timers/)
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_PWMDriver.pdf` — IO (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Period and duty cycle
- Fixed and variable period channels
- Notifications
- Output diagnosis

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | PWM generation | `01_learning/01_pwm_generation.md` | planned |
| 02 | PWM driver in the package | `01_learning/02_pwm_driver_in_the_package.md` | planned |

## In the Reference Package
- `Mcal/Pwm`; duty cycles are requested by application functions through device encapsulation and IO services.
- Package pages: [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/), [NeoIoSrv](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/13_IO-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
