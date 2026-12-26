# Combustion

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Combustion: combustion control and estimation, glow system, misfire detection, torque correction and lambda adaptation.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Combustion control
- Combustion estimation
- Glow system
- Misfire detection
- Torque correction
- Lambda adaptation

## Map
```mermaid
flowchart TB
  G["03 · Glow system<br/>How does it burn when cold?"]
  C["01 · Combustion control<br/>Is it burning as wanted?"]
  E["02 · Combustion estimation<br/>What if there is no sensor?"] --> C
  W["05 · Torque correction<br/>Is the speed signal true?"] --> E
  M["04 · Misfire detection<br/>Did it burn at all?"]
  L["06 · Lambda adaptation<br/>Does the fuel fit the air?"]
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  class G,C,E,W,M,L app
```
*An arrow means "delivers a signal to". Start with note 01. Notes 02 and 05 follow the signal back to its origin. Notes 03, 04 and 06 can be read on their own.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). All notes are drafts:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Combustion control](01_learning/01_combustion_control.md) · [practice](04_practice/01_combustion_control.toml) | `01_learning/01_combustion_control.md` | reviewed |
| 02 | [Combustion estimation](01_learning/02_combustion_estimation.md) · [practice](04_practice/02_combustion_estimation.toml) | `01_learning/02_combustion_estimation.md` | reviewed |
| 03 | [Glow system](01_learning/03_glow_system.md) · [practice](04_practice/03_glow_system.toml) | `01_learning/03_glow_system.md` | reviewed |
| 04 | [Misfire detection](01_learning/04_misfire_detection.md) · [practice](04_practice/04_misfire_detection.toml) | `01_learning/04_misfire_detection.md` | reviewed |
| 05 | [Torque correction: the toothed-wheel correction behind it](01_learning/05_torque_correction.md) · [practice](04_practice/05_torque_correction.toml) | `01_learning/05_torque_correction.md` | reviewed |
| 06 | [Lambda adaptation](01_learning/06_lambda_adaptation.md) · [practice](04_practice/06_lambda_adaptation.toml) | `01_learning/06_lambda_adaptation.md` | reviewed |

## In the Reference Package
- `NeoCmbCtl`, `NeoCmbEst`, `NeoGlwSys`, `NeoMisfDet`, `NeoTWCor`, `NeoLamAd`.
- Package pages: [NeoCmbCtl](../../18_Package-Atlas/03_Combustion-System/), [NeoCmbEst](../../18_Package-Atlas/03_Combustion-System/), [NeoGlwSys](../../18_Package-Atlas/03_Combustion-System/), [NeoMisfDet](../../18_Package-Atlas/03_Combustion-System/), [NeoTWCor](../../18_Package-Atlas/03_Combustion-System/), [NeoLamAd](../../18_Package-Atlas/03_Combustion-System/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
