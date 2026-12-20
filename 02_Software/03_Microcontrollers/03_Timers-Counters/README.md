# Timers / Counters

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
Time bases, input capture and the generic timer module used for engine-angle-based events.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ STM32 TIMERS (YouTube Playlist)](https://www.youtube.com/playlist?list=PLfIJKC1ud8gjLZBzjE3kKBMDEH_lUc428)
- 📝 Articles:
  - [📝 Introduction to Microcontroller Timers: Periodic Timers](https://www.allaboutcircuits.com/technical-articles/introduction-to-microcontroller-timers-periodic-timers/)
  - [📝 AVR Timer programming](https://exploreembedded.com/wiki/AVR_Timer_programming)
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_GPTDriver.pdf` — MCAL (R19-11)
  - `AUTOSAR_SWS_ICUDriver.pdf` — IO (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- General-purpose timers (GPT)
- Input capture (ICU)
- Generic timer module: channels, angle clock
- Timer interrupts

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | General purpose timers | `01_learning/01_general_purpose_timers.md` | planned |
| 02 | Input capture | `01_learning/02_input_capture.md` | planned |
| 03 | Generic timer module | `01_learning/03_generic_timer_module.md` | planned |

## In the Reference Package
- `Mcal/Gpt`, `Mcal/Icu` and the timer-module driver `neo_Gtm`.
- `NeoEpm` uses capture and timer channels for crank and cam sensing; `NeoCDShdG` holds timer-module helper functions.
- Package pages: [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/), [NeoEpm](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/10_Complex-Drivers/), [NeoCDShdG](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/10_Complex-Drivers/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
