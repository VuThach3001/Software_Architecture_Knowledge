# Crypto Stack

> 🟧 Recommended · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Cryptographic services: crypto service manager, interface and driver, secure on-board communication, key management and intrusion detection.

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
  - `AUTOSAR_SWS_CryptoServiceManager.pdf` — Crypto (R19-11)
  - `AUTOSAR_SWS_CryptoInterface.pdf` — Crypto (R19-11)
  - `AUTOSAR_SWS_CryptoDriver.pdf` — Crypto (R19-11)
  - `AUTOSAR_SWS_SecureOnboardCommunication.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_KeyManager.pdf` — Crypto (R19-11)
  - `AUTOSAR_SWS_IntrusionDetectionSystemManager.pdf` — Security (R20-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Csm, CryIf, Crypto driver
- SecOC
- Key manager
- Intrusion detection

## Map
```mermaid
flowchart TB
  K["03 · KeyM<br/>How do keys get in?"] --> C["01 · Csm, CryIf, driver<br/>Who computes, and when?"]
  S["02 · SecOC<br/>Is this message genuine?"] --> C
  S -->|"failed check"| I["04 · IdsM<br/>Is this an attack?"]
  I -->|"optional signature"| C
  classDef svc fill:#e6d9ff,color:#302448
  class K,C,S,I svc
```
*Read note 01 first. The other three modules are its users.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Note 01 has seven practice items,
note 02 has eight, note 03 has seven and note 04 has seven.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Csm, CryIf and the crypto driver](01_learning/01_csm_cryif_crypto_driver.md) · [practice](04_practice/01_csm_cryif_crypto_driver.toml) | `01_learning/01_csm_cryif_crypto_driver.md` | draft |
| 02 | [Secure onboard communication](01_learning/02_secure_onboard_communication.md) · [practice](04_practice/02_secure_onboard_communication.toml) | `01_learning/02_secure_onboard_communication.md` | draft |
| 03 | [Key manager](01_learning/03_key_manager.md) · [practice](04_practice/03_key_manager.toml) | `01_learning/03_key_manager.md` | draft |
| 04 | [Intrusion detection](01_learning/04_intrusion_detection.md) · [practice](04_practice/04_intrusion_detection.toml) | `01_learning/04_intrusion_detection.md` | draft |

## In the Reference Package
- `NeoSecServices` (Csm, CryIf, Crypto with HSM back-end, SecOC, KeyM, IdsM).
- Package pages: [NeoSecServices](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/17_AUTOSAR-Libraries/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
