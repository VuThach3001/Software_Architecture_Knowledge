# UDS and OBD

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package · Added to the roadmap

## Overview
ISO 14229 UDS services and sessions, and on-board diagnostics: OBD services and readiness.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_DiagnosticCommunicationManager.pdf` — Diagnostics (R19-11)

## Key Concepts
- Sessions and security access
- Service identifiers and responses
- DTC services
- OBD services and readiness

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | UDS services and sessions | `01_learning/01_uds_services_and_sessions.md` | planned |
| 02 | OBD modes and readiness | `01_learning/02_obd_modes_and_readiness.md` | planned |

## In the Reference Package
- `NeoComDia` (Dcm with UDS and OBD service handlers), `NeoDiaBas` (OBD services 1 to 9 per ISO 15031).
- Package pages: [NeoComDia](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoDiaBas](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
