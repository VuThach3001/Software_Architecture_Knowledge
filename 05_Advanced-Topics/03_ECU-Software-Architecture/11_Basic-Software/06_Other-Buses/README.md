# Other Buses

> ⬜ Optional · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The other buses of the reference package: LIN, FlexRay with OS synchronisation, SENT and serial links to companion chips.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_LINInterface.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_FlexRayInterface.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_OS.pdf`: schedule table synchronisation (R19-11)
  - `AUTOSAR_SWS_SPIHandlerDriver.pdf`: job priorities and asynchronous transmission (R19-11)

## Key Concepts
- LIN stack
- FlexRay stack
- FlexRay–OS synchronisation
- SENT stack
- Serial links to companion chips

## Map
```mermaid
flowchart TB
  U["Application and diagnostics"]
  U --- L["01 · LIN<br/>Which table is running?"]
  U --- F["02 · FlexRay<br/>What starts the job list?"]
  U --- S["04 · SENT<br/>How does an edge become a value?"]
  U --- C["05 · Links to companion chips<br/>What waits in the queue?"]
  F --> O["03 · FlexRay and OS time<br/>Do the clocks agree?"]
  classDef app fill:#cfe8ff,color:#16324a
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef cdd fill:#fff3b0,color:#443a10
  classDef mcal fill:#ffd6d6,color:#512321
  classDef os fill:#e0e0e0,color:#222
  class U app
  class L,F ecu
  class S cdd
  class C mcal
  class O os
```
*Each bus has its own clock and its own way into the software. Each note answers the question in its box.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [LIN stack](01_learning/01_lin_stack.md) · [practice](04_practice/01_lin_stack.toml) | `01_learning/01_lin_stack.md` | draft |
| 02 | [FlexRay stack](01_learning/02_flexray_stack.md) · [practice](04_practice/02_flexray_stack.toml) | `01_learning/02_flexray_stack.md` | draft |
| 03 | [FlexRay–OS synchronisation](01_learning/03_flexray_os_synchronisation.md) · [practice](04_practice/03_flexray_os_synchronisation.toml) | `01_learning/03_flexray_os_synchronisation.md` | draft |
| 04 | [SENT stack](01_learning/04_sent_stack.md) · [practice](04_practice/04_sent_stack.toml) | `01_learning/04_sent_stack.md` | draft |
| 05 | [Serial links to companion chips](01_learning/05_serial_links_to_companion_chips.md) · [practice](04_practice/05_serial_links_to_companion_chips.toml) | `01_learning/05_serial_links_to_companion_chips.md` | draft |

## In the Reference Package
- Configured and used: `NeoLinStack`, `NeoFrStack`, `NeoSentStack`, and in `Mcal` the microsecond channel driver `neo_Msc`.
- In the source tree but not active in this build: `NeoOs/neo_FrOsSync` (strategy off) and the chip-to-chip driver `Mcal/neo_C2c` (no configuration).
- Package pages: [NeoLinStack](../../18_Package-Atlas/11_Communication-Stack/), [NeoFrStack](../../18_Package-Atlas/11_Communication-Stack/), [NeoSentStack](../../18_Package-Atlas/11_Communication-Stack/), [Mcal](../../18_Package-Atlas/09_MCAL/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
