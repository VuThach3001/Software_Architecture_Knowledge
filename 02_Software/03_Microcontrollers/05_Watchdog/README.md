# Watchdog

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
Watchdogs reset a controller that stopped working; an ECU combines internal watchdogs, an external watchdog chip and a software supervision chain.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ The Watchdog Timer on Arduino](https://www.youtube.com/watch?v=AzZBgH67mgE)
  - [🎞️ WATCHDOGS in STM32 || IWDG and WWDG || CubeIDE](https://www.youtube.com/watch?v=AelNsnpfbcM)
- 📝 Articles:
  - [📝 A Guide to Watchdog Timers for Embedded Systems](https://interrupt.memfault.com/blog/firmware-watchdog-best-practices)
  - [📝 Watchdog Timers in Microcontrollers](https://www.allaboutcircuits.com/technical-articles/watchdog-timers-microcontroller-timers/)
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_WatchdogDriver.pdf` — Safety (R19-11)
  - `AUTOSAR_SWS_WatchdogInterface.pdf` — Safety (R19-11)
  - `AUTOSAR_SWS_WatchdogManager.pdf` — Safety (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Timeout and window watchdogs
- Internal and external watchdogs
- Triggering from a supervision manager
- Alive, deadline and logical supervision

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Internal and external watchdogs | `01_learning/01_internal_and_external_watchdogs.md` | planned |
| 02 | Watchdog supervision chain | `01_learning/02_watchdog_supervision_chain.md` | planned |

## In the Reference Package
- `Mcal/Wdg` per core, `NeoWdgS` (WdgM and WdgIf), `NeoWdgSApl` (supervision adapters).
- `NeoSftyHw` handles the external watchdog and the shut-off paths.
- Package pages: [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/), [NeoWdgS](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoWdgSApl](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoSftyHw](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
