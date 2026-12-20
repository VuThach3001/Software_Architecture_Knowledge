# Communication Stack

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Communication Stack cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoCanStack — CAN controller driver, interface, state manager, network management and transceiver.
- NeoComCo — Network-management application adapters and communication coordination.
- NeoComDia — Diagnostic communication manager with UDS and OBD service handlers.
- NeoComEOL — End-of-line and service routines.
- NeoComPtc — Transport layers and the measurement protocol.
- NeoComServices — Signal-level communication and communication management.
- NeoComVeh — Vehicle-specific communication layers built from the network matrix.
- NeoFrStack — FlexRay driver, interface, state manager, network management and transceiver.
- NeoLinStack — LIN driver, interface, state manager and transceiver.
- NeoSentStack — SENT sensor protocol driver and interface.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoCanStack | `01_learning/01_NeoCanStack.md` | planned |
| 02 | NeoComCo | `01_learning/02_NeoComCo.md` | planned |
| 03 | NeoComDia | `01_learning/03_NeoComDia.md` | planned |
| 04 | NeoComEOL | `01_learning/04_NeoComEOL.md` | planned |
| 05 | NeoComPtc | `01_learning/05_NeoComPtc.md` | planned |
| 06 | NeoComServices | `01_learning/06_NeoComServices.md` | planned |
| 07 | NeoComVeh | `01_learning/07_NeoComVeh.md` | planned |
| 08 | NeoFrStack | `01_learning/08_NeoFrStack.md` | planned |
| 09 | NeoLinStack | `01_learning/09_NeoLinStack.md` | planned |
| 10 | NeoSentStack | `01_learning/10_NeoSentStack.md` | planned |

## In the Reference Package
- Layer: services.
- `NeoCanStack`: 5 module folders; 19 arxml, 71 c, 18 h, 15 java, 48 tpl.
- `NeoComCo`: 5 module folders; 5 arxml, 3 c, 7 h, 16 tpl, 9 xml.
- `NeoComDia`: 42 module folders; 13 arxml, 219 c, 146 h, 6 java, 52 tpl, 24 xml.
- `NeoComEOL`: 70 module folders; 72 c, 199 h, 96 xml.
- `NeoComPtc`: 8 module folders; 18 arxml, 82 c, 43 h, 30 tpl, 7 xml.
- `NeoComServices`: 8 module folders; 19 arxml, 168 c, 29 h, 23 java, 123 tpl, 1 xml.
- `NeoComVeh`: 19 module folders; 60 arxml, 15 c, 46 h, 6 java, 212 tpl, 33 xml.
- `NeoFrStack`: 5 module folders; 12 arxml, 32 c, 14 h, 38 java, 46 tpl.
- `NeoLinStack`: 5 module folders; 11 arxml, 44 c, 17 h, 15 java, 47 tpl.
- `NeoSentStack`: 4 module folders; 10 arxml, 40 c, 10 h, 14 tpl.
- Package pages: [NeoCanStack](./), [NeoComCo](./), [NeoComDia](./), [NeoComEOL](./), [NeoComPtc](./), [NeoComServices](./), [NeoComVeh](./), [NeoFrStack](./), [NeoLinStack](./), [NeoSentStack](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
