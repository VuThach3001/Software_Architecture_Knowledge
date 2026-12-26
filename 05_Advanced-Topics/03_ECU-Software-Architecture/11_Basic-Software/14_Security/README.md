# Security

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Security packages: HSM firmware and driver, crypto services, key manager, secure boot, secure debug and feature activation, software update, intrusion detection, immobiliser and access.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_CryptoServiceManager.pdf` — Crypto (R19-11)
  - `AUTOSAR_SWS_KeyManager.pdf` — Crypto (R19-11)
  - `AUTOSAR_SWS_IntrusionDetectionSystemManager.pdf` — Security (R20-11)

## Key Concepts
- Security packages tour
- HSM firmware and driver
- Crypto services
- Key manager
- Secure boot
- Secure debug and feature activation
- Software update
- Intrusion detection
- Immobiliser and access

## Map
```mermaid
flowchart TB
  N1["01 · Security packages tour<br/>Which question does each package answer?"]
  N1 --> N2["02 · HSM<br/>Where are the secrets?"]
  N2 --> N3["03 · Crypto services<br/>Which tool fits the goal?"]
  N3 --> N4["04 · Key manager<br/>Who controls the keys?"]
  N4 --> N5["05 · Secure boot<br/>Is the software genuine?"]
  N4 --> N6["06 · Debug and features<br/>Who may open what?"]
  N5 --> N7["07 · Software update<br/>How does it change safely?"]
  N6 --> N9["09 · Immobiliser and access<br/>Who may start the engine?"]
  N7 --> N8["08 · Intrusion detection<br/>What if something gets through?"]
  N8 -.->|"leads to"| N7
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#17324d
  class N1,N2,N3,N4,N5,N6,N7,N8 svc
  class N9 app
```
*Notes 02 to 04 are the foundation. Notes 05 to 09 use it. All notes explain general mechanisms and make no statement about the protection of a particular build.*

## Notes
Each note has seven practice items in `04_practice/`. All worked examples use invented numbers.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Security packages tour](01_learning/01_security_packages_tour.md) · [practice](04_practice/01_security_packages_tour.toml) | `01_learning/01_security_packages_tour.md` | reviewed |
| 02 | [HSM firmware and driver](01_learning/02_hsm_firmware_and_driver.md) · [practice](04_practice/02_hsm_firmware_and_driver.toml) | `01_learning/02_hsm_firmware_and_driver.md` | reviewed |
| 03 | [Crypto services](01_learning/03_crypto_services.md) · [practice](04_practice/03_crypto_services.toml) | `01_learning/03_crypto_services.md` | reviewed |
| 04 | [Key manager](01_learning/04_key_manager.md) · [practice](04_practice/04_key_manager.toml) | `01_learning/04_key_manager.md` | reviewed |
| 05 | [Secure boot](01_learning/05_secure_boot.md) · [practice](04_practice/05_secure_boot.toml) | `01_learning/05_secure_boot.md` | reviewed |
| 06 | [Secure debug and feature activation](01_learning/06_secure_debug_and_feature_activation.md) · [practice](04_practice/06_secure_debug_and_feature_activation.toml) | `01_learning/06_secure_debug_and_feature_activation.md` | reviewed |
| 07 | [Software update](01_learning/07_software_update.md) · [practice](04_practice/07_software_update.toml) | `01_learning/07_software_update.md` | reviewed |
| 08 | [Intrusion detection](01_learning/08_intrusion_detection.md) · [practice](04_practice/08_intrusion_detection.toml) | `01_learning/08_intrusion_detection.md` | reviewed |
| 09 | [Immobiliser and access](01_learning/09_immobiliser_and_access.md) · [practice](04_practice/09_immobiliser_and_access.toml) | `01_learning/09_immobiliser_and_access.md` | reviewed |

## In the Reference Package
- `NeoSecServices` (Csm, CryIf, Crypto, SecOC, KeyM, IdsM), `NeoSecuMgr` (HSM driver, secure boot, debug, feature activation, software update), `NeoSIA` (immobiliser, access protection of memory ranges).
- Package pages: [NeoSecServices](../../18_Package-Atlas/17_AUTOSAR-Libraries/), [NeoSecuMgr](../../18_Package-Atlas/12_Infrastructure/), [NeoSIA](../../18_Package-Atlas/01_Application-Supervisor/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
