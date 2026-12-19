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
- CanStack — CAN controller driver, interface, state manager, network management and transceiver.
- ComCo — Network-management application adapters and communication coordination.
- ComDia — Diagnostic communication manager with UDS and OBD service handlers.
- ComEOL — End-of-line and service routines.
- ComPtc — Transport layers and the measurement protocol.
- ComServices — Signal-level communication and communication management.
- ComVeh — Vehicle-specific communication layers built from the network matrix.
- FrStack — FlexRay driver, interface, state manager, network management and transceiver.
- LinStack — LIN driver, interface, state manager and transceiver.
- SentStack — SENT sensor protocol driver and interface.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | CanStack | `01_learning/01_CanStack.md` | planned |
| 02 | ComCo | `01_learning/02_ComCo.md` | planned |
| 03 | ComDia | `01_learning/03_ComDia.md` | planned |
| 04 | ComEOL | `01_learning/04_ComEOL.md` | planned |
| 05 | ComPtc | `01_learning/05_ComPtc.md` | planned |
| 06 | ComServices | `01_learning/06_ComServices.md` | planned |
| 07 | ComVeh | `01_learning/07_ComVeh.md` | planned |
| 08 | FrStack | `01_learning/08_FrStack.md` | planned |
| 09 | LinStack | `01_learning/09_LinStack.md` | planned |
| 10 | SentStack | `01_learning/10_SentStack.md` | planned |

## In the Reference Package
- Layer: services.
- `CanStack`: 5 module folders; 19 arxml, 71 c, 18 h, 15 java, 48 tpl.
- `ComCo`: 5 module folders; 5 arxml, 3 c, 7 h, 16 tpl, 9 xml.
- `ComDia`: 42 module folders; 13 arxml, 219 c, 146 h, 6 java, 52 tpl, 24 xml.
- `ComEOL`: 70 module folders; 72 c, 199 h, 96 xml.
- `ComPtc`: 8 module folders; 18 arxml, 82 c, 43 h, 30 tpl, 7 xml.
- `ComServices`: 8 module folders; 19 arxml, 168 c, 29 h, 23 java, 123 tpl, 1 xml.
- `ComVeh`: 19 module folders; 60 arxml, 15 c, 46 h, 6 java, 212 tpl, 33 xml.
- `FrStack`: 5 module folders; 12 arxml, 32 c, 14 h, 38 java, 46 tpl.
- `LinStack`: 5 module folders; 11 arxml, 44 c, 17 h, 15 java, 47 tpl.
- `SentStack`: 4 module folders; 10 arxml, 40 c, 10 h, 14 tpl.
- Package pages: [CanStack](./), [ComCo](./), [ComDia](./), [ComEOL](./), [ComPtc](./), [ComServices](./), [ComVeh](./), [FrStack](./), [LinStack](./), [SentStack](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
