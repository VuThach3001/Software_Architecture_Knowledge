# Power Management

> 🟧 Recommended · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
Power modes, wake-up and the after-run that keeps an engine ECU alive after ignition off.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ SLEEP Mode in STM32F103 || CubeIDE || Low Power Mode || Current Consumption](https://www.youtube.com/watch?v=2rKcsGkCG0s)
  - [🎞️ STOP MODE in STM32 || CubeIDE || Low Power Mode](https://www.youtube.com/watch?v=UtQhc4XV8k4)
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_ECUStateManager.pdf` — ModeManagement (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Terminal 15 (ignition) and main relay
- After-run
- Wake-up sources
- Low-power modes

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Power modes and wakeup | `01_learning/01_power_modes_and_wakeup.md` | planned |
| 02 | Main relay terminal 15 and after run | `01_learning/02_main_relay_terminal_15_and_after_run.md` | planned |

## In the Reference Package
- `NeoSysB` (system control: main relay, terminal 15, power, real-time clock).
- `NeoESM` (EcuM) drives the shutdown sequence.
- Package pages: [NeoSysB](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoESM](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
