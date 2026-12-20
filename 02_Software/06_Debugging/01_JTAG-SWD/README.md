# JTAG / SWD

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package

## Overview
Debug ports and emulation interfaces: how debuggers and calibration tools reach a running ECU.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ STM32 + SWD + ST-Link + CubeIDE | Debugging on Custom Hardware Tutorial - Phil's Lab #4](https://www.youtube.com/watch?v=qMUzLU636s8)
- 📝 Articles:
  - [📝 A Deep Dive into ARM Cortex-M Debug Interfaces](https://interrupt.memfault.com/blog/a-deep-dive-into-arm-cortex-m-debug-interfaces)
  - [📝 Diving into JTAG protocol. Part 1 — Overview](https://medium.com/@aliaksandr.kavalchuk/diving-into-jtag-protocol-part-1-overview-fbdc428d3a16)
  - [📝 Diving into JTAG protocol. Part 2 — Debugging](https://medium.com/@aliaksandr.kavalchuk/diving-into-jtag-protocol-part-2-debugging-56a566db3cf8)
  - [📝 Diving into JTAG protocol. Part 3 — Boundary Scan](https://medium.com/@aliaksandr.kavalchuk/diving-into-jtag-part-3-boundary-scan-17f9975ecc59)
- 🔗 Links:
  - [🔗 Guide: Connecting your debugger](https://stm32-base.org/guides/connecting-your-debugger.html)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- JTAG and SWD
- Debug and trace
- Emulation interfaces for calibration

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Debug port and emulation interface | `01_learning/01_debug_port_and_emulation_interface.md` | planned |

## In the Reference Package
- Calibration emulation interfaces are supported by `NeoCalSup`; trace instrumentation is added in the build's post-processing.
- Package pages: [NeoCalSup](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
