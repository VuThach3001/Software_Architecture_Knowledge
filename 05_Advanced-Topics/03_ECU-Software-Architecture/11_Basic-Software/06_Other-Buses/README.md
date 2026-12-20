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

## Key Concepts
- LIN stack
- FlexRay stack
- FlexRay–OS synchronisation
- SENT stack
- Serial links to companion chips

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | LIN stack | `01_learning/01_lin_stack.md` | planned |
| 02 | Flexray stack | `01_learning/02_flexray_stack.md` | planned |
| 03 | Flexray OS synchronisation | `01_learning/03_flexray_os_synchronisation.md` | planned |
| 04 | SENT stack | `01_learning/04_sent_stack.md` | planned |
| 05 | Serial links to companion chips | `01_learning/05_serial_links_to_companion_chips.md` | planned |

## In the Reference Package
- `NeoLinStack`, `NeoFrStack`, `NeoOs/neo_FrOsSync`, `NeoSentStack`, chip-to-chip and microsecond-bus drivers (`neo_C2c`, `neo_Msc`) in `Mcal`.
- Package pages: [NeoLinStack](../../18_Package-Atlas/11_Communication-Stack/), [NeoFrStack](../../18_Package-Atlas/11_Communication-Stack/), [NeoSentStack](../../18_Package-Atlas/11_Communication-Stack/), [Mcal](../../18_Package-Atlas/09_MCAL/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
