# End-to-End Protection

> 🟧 Recommended · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Protecting safety-related data on its way between components and ECUs: CRC library, E2E profiles and the E2E transformer.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ AUTOSAR Basics | AUTOSAR Tutorial | Architecture | Automotive](https://www.youtube.com/watch?v=7b5BY1IAfwY)
  - [🎞️ Introduction to AUTOSAR](https://www.youtube.com/watch?v=NfZI8wvgZPo)
  - [🎞️ Udemy - Autosar Architecture (Learn from Scratch with Demo)](https://www.udemy.com/course/autosar-architecture/)
- 📝 Articles:
  - [📝 OSEK OS Overview](https://www.autosartoday.com/posts/osek_os_overview)
- 🔗 Links:
  - [🔗 AUTOSAR Standards](https://www.autosar.org/standards)
  - [💎 🔗 OSEK/VDX Operating System Specification 2.2.3](https://www.osek-vdx.org/mirror/os223.pdf)
  - [💎 🔗 OSEK/VDX OIL (OSEK Implementation Language) Specification 2.4.1](https://www.osek-vdx.org/mirror/oil241.pdf)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_CRCLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_E2ELibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_E2ETransformer.pdf` — Communication (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- CRC library
- E2E profiles: counter, data ID, CRC
- E2E state machine
- E2E transformer

## Map
```mermaid
flowchart LR
  A["01 · CRC library<br/>Are the bytes unchanged?"] --> B["02 · E2E profiles<br/>Right message, right order?"]
  B --> C["02 · State machine<br/>Can I trust the communication?"]
  C --> D["03 · E2E transformer<br/>Who calls all this?"]
  classDef lib fill:#e6d9ff,color:#302448
  classDef rte fill:#ffe4b3,color:#4a3208
  class A,B,C lib
  class D rte
```
*Each step answers a wider question. The CRC looks at bytes, the profile at one message, the state machine at several messages.*

## Notes
Each note has seven practice items in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [CRC library](01_learning/01_crc_library.md) · [practice](04_practice/01_crc_library.toml) | `01_learning/01_crc_library.md` | reviewed |
| 02 | [E2E profiles and state machine](01_learning/02_e2e_profiles_and_state_machine.md) · [practice](04_practice/02_e2e_profiles_and_state_machine.toml) | `01_learning/02_e2e_profiles_and_state_machine.md` | reviewed |
| 03 | [E2E transformer](01_learning/03_e2e_transformer.md) · [practice](04_practice/03_e2e_transformer.toml) | `01_learning/03_e2e_transformer.md` | reviewed |

## In the Reference Package
- `NeoE2EServices` (Crc, E2E, E2EXf, wrapper).
- Package pages: [NeoE2EServices](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/17_AUTOSAR-Libraries/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
