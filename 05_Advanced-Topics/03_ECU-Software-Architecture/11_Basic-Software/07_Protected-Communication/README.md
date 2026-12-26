# Protected Communication

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Protected communication: CRC and E2E services, the E2E transformer and wrapper, and secure on-board communication.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_CRCLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_E2ELibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_E2ETransformer.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_SecureOnboardCommunication.pdf` — Communication (R19-11)

## Key Concepts
- CRC and E2E services
- E2E transformer and wrapper
- Secure on-board communication

## Map
```mermaid
flowchart LR
  A["01 · CRC and E2E library<br/>What is built, where is it placed?"] --> B["02 · Transformer and wrapper<br/>Who supplies settings and state?"]
  B --> P["Message with<br/>CRC and counter"]
  C["03 · SecOC<br/>Which file does which step?"] --> Q["Message with freshness<br/>and authentication code"]
  P --> R["PDU Router and<br/>bus interfaces"]
  Q --> R
  classDef svc fill:#e6d9ff,color:#302448
  classDef out fill:#e0e0e0,color:#222222
  class A,B,C svc
  class P,Q,R out
```
*Notes 01 and 02 build protection against random errors. Note 03 builds protection against forged messages.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [CRC and E2E services](01_learning/01_crc_and_e2e_services.md) · [practice](04_practice/01_crc_and_e2e_services.toml) | `01_learning/01_crc_and_e2e_services.md` | reviewed |
| 02 | [E2E transformer and wrapper](01_learning/02_e2e_transformer_and_wrapper.md) · [practice](04_practice/02_e2e_transformer_and_wrapper.toml) | `01_learning/02_e2e_transformer_and_wrapper.md` | reviewed |
| 03 | [Secure onboard communication](01_learning/03_secure_onboard_communication.md) · [practice](04_practice/03_secure_onboard_communication.toml) | `01_learning/03_secure_onboard_communication.md` | reviewed |

## In the Reference Package
- `NeoE2EServices` (Crc, E2E, E2EXf, wrapper), `NeoSecServices/SecOC`.
- Package pages: [NeoE2EServices](../../18_Package-Atlas/17_AUTOSAR-Libraries/), [NeoSecServices](../../18_Package-Atlas/17_AUTOSAR-Libraries/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
