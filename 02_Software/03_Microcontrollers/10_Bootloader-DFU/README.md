# Bootloader / DFU

> 🟧 Recommended · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
Boot stages from reset to the application, the boot control blocks that select what runs, and reprogramming over diagnostics.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ How to Create a Super Simple Bootloader](https://www.youtube.com/watch?v=OkUQ3iMmiYQ&list=PLnMKNibPkDnEb1sphpdFJ3bR9dNy7S6mO)
  - [🎞️ Blinky To Bootloader: Bare Metal Programming Series (YouTube Playlist)](https://www.youtube.com/playlist?list=PLP29wDx6QmW7HaCrRydOnxcy8QmW0SNdQ)
  - [🎞️💎 Udemy – STM32Fx Microcontroller Custom Bootloader Development](https://www.udemy.com/course/stm32f4-arm-cortex-mx-custom-bootloader-development/)
- 📝 Articles:
  - [📝 Basics to Developing Bootloader for Arduino](https://www.electronicwings.com/arduino/basics-to-developing-bootloader-for-arduino)
  - [📝 From Zero to main(): How to Write a Bootloader from Scratch](https://interrupt.memfault.com/blog/how-to-write-a-bootloader-from-scratch)
  - [📝 Simple AVR Bootloader tutorial](https://www.pocketmagic.net/simple-avr-bootloader-tutorial/)
  - [📝💎 Device Firmware Update Cookbook](https://interrupt.memfault.com/blog/device-firmware-update-cookbook)
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_DiagnosticCommunicationManager.pdf` — Diagnostics (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Boot stages
- Boot control blocks and validity
- Reprogramming over UDS
- Secure boot

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Boot stages | `01_learning/01_boot_stages.md` | planned |
| 02 | Boot control blocks | `01_learning/02_boot_control_blocks.md` | planned |
| 03 | Reprogramming over diagnostics | `01_learning/03_reprogramming_over_diagnostics.md` | planned |

## In the Reference Package
- `NeoBootCtrl` (boot control blocks, delivered as generated hex files).
- `NeoSecuMgr` (secure boot, software update); reprogramming services in `NeoComDia`.
- Package pages: [NeoBootCtrl](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoSecuMgr](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoComDia](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
