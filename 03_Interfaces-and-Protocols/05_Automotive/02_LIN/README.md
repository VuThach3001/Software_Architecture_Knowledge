# LIN

> ⬜ Optional · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
LIN: a cheap one-wire bus. One commander (master) starts every frame and follows a schedule table.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_LINInterface.pdf` — Communication (R19-11)

## Key Concepts
- Header from the commander, response from the publisher
- Break, sync byte and protected identifier
- Classic and enhanced checksum
- Unconditional, event-triggered, sporadic and diagnostic frames
- Schedule table and slot length
- Sleep and wake-up

## Map
```mermaid
flowchart LR
  A["01 · Frame and schedule<br/>bytes and times on the wire"] --> B["LIN stack in general<br/>modules and calls"]
  B --> C["LIN stack in the<br/>reference package"]
  classDef note fill:#cfe8ff,color:#152f43
  classDef other fill:#e0e0e0,color:#222222
  class A note
  class B,C other
```
*Start with the wire. Then follow the frame into the AUTOSAR modules and into the reference package.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [LIN frame and schedule](01_learning/01_lin_frame_and_schedule.md) · [practice](04_practice/01_lin_frame_and_schedule.toml) | `01_learning/01_lin_frame_and_schedule.md` | reviewed |

## In the Reference Package
- `NeoLinStack` (Lin, LinIf, LinSM, LinTrcv).
- Notes: [LIN stack in general](../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/10_lin_stack.md), [LIN stack in the reference package](../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/01_learning/01_lin_stack.md)
- Package pages: [NeoLinStack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
