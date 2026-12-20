# UART

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
UART framing and baud rates; the physical basis of LIN.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️👶 Understanding UART](https://www.youtube.com/watch?v=sTHckUyxwp8)
  - [🎞️ how does UART work??? (explained clearly)](https://www.youtube.com/watch?v=V6m2skVlsQI)
  - [🎞️ Basics of UART Communication | UART Frame Structure | RS 232 Basics | Part1](https://www.youtube.com/watch?v=JuvWbRhhpdI)
  - [🎞️ Understanding UART Communication Programming | UART Peripherals | Part 2](https://www.youtube.com/watch?v=QmjKRwgddxw)
  - [🎞️ The RS-232 protocol](https://www.youtube.com/watch?v=AHYNxpqKqwo)
- 📝 Articles:
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Frame: start, data, parity, stop
- Baud rate and sampling
- LIN on UART hardware

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | UART frame and LIN physical basis | `01_learning/01_uart_frame_and_lin_physical_basis.md` | planned |

## In the Reference Package
- LIN frames are driven through UART-capable hardware by the LIN driver in `NeoLinStack`.
- Package pages: [NeoLinStack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
