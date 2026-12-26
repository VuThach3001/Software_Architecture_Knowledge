# FlexRay

> ⬜ Optional · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
FlexRay: a time-triggered bus with two channels. All nodes follow one plan: a cycle with a static and a dynamic segment.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_FlexRayInterface.pdf` — Communication (R19-11)

## Key Concepts
- Cycle: static segment, dynamic segment, symbol window, network idle time
- Static slots and minislots
- Cycle counter, base cycle and repetition
- Microtick, macrotick and global time
- Clock correction and cold start

## Map
```mermaid
flowchart LR
  A["01 · Cycle and segments<br/>who sends when"] --> B["FlexRay stack in general<br/>jobs and buffers"]
  B --> C["FlexRay stack in the<br/>reference package"]
  C --> D["FlexRay–OS<br/>synchronisation"]
  classDef note fill:#cfe8ff,color:#152f43
  classDef other fill:#e0e0e0,color:#222222
  class A note
  class B,C,D other
```
*Start with the cycle. The other notes explain how software meets the slots.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Cycle static and dynamic segments](01_learning/01_cycle_static_and_dynamic_segments.md) · [practice](04_practice/01_cycle_static_and_dynamic_segments.toml) | `01_learning/01_cycle_static_and_dynamic_segments.md` | reviewed |

## In the Reference Package
- `NeoFrStack` (Fr, FrIf, FrNm, FrSM, FrTrcv) and `NeoOs/neo_FrOsSync`.
- Notes: [FlexRay stack in general](../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/11_flexray_stack.md), [FlexRay stack in the reference package](../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/01_learning/02_flexray_stack.md), [FlexRay–OS synchronisation](../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/01_learning/03_flexray_os_synchronisation.md)
- Package pages: [NeoFrStack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoOs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
