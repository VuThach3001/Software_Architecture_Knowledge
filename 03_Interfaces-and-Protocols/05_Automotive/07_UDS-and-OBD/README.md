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
- Service identifiers, positive and negative responses
- Sessions, S3, P2 and P2\*, response pending
- Reading data, routines and trouble codes with their status byte
- OBD services 01 to 0A, support bits and scaling
- Pending, confirmed and permanent codes
- Readiness, PID 01

## Map
```mermaid
flowchart LR
  T["Tester"] --> U["01 · UDS<br/>sessions, data, routines, faults"]
  T --> O["02 · OBD<br/>values, codes, readiness"]
  U --> M["Dcm module<br/>AUTOSAR topic"]
  O --> M
  O -->|"OBD on UDS"| U
  classDef ext fill:#e0e0e0,color:#222222
  classDef svc fill:#e6d9ff,color:#302448
  class T ext
  class U,O,M svc
```
*The manufacturer defines the content of UDS, the law defines the content of OBD. Newer OBD uses the UDS services.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [UDS services and sessions](01_learning/01_uds_services_and_sessions.md) · [practice](04_practice/01_uds_services_and_sessions.toml) | `01_learning/01_uds_services_and_sessions.md` | reviewed |
| 02 | [OBD modes and readiness](01_learning/02_obd_modes_and_readiness.md) · [practice](04_practice/02_obd_modes_and_readiness.toml) | `01_learning/02_obd_modes_and_readiness.md` | reviewed |

## In the Reference Package
- `NeoComDia` (Dcm with UDS and OBD service handlers), `NeoDiaBas` (OBD services 1 to 9 per ISO 15031).
- Package pages: [NeoComDia](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoDiaBas](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
