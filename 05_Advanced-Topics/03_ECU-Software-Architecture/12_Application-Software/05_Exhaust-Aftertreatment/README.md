# Exhaust Aftertreatment

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Exhaust after-treatment: exhaust model and temperature management, exhaust devices, oxidation catalyst, particulate filter, NOx storage catalyst, SCR, dosing, exhaust-gas sensors, inducement and tampering detection.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
  - [🔗 Regulation (EU) 2024/1257, "Euro 7" (EUR-Lex)](https://eur-lex.europa.eu/eli/reg/2024/1257/oj/eng)
  - [🔗 Regulation (EU) No 582/2011, Annex XIII, NOx control measures, version of 1 July 2013 (legislation.gov.uk)](https://www.legislation.gov.uk/eur/2011/582/annex/XIII/2013-07-01)
  - [🔗 Final rule of December 2026 on SCR-equipped diesel engines (US EPA)](https://www.epa.gov/regulations-emissions-vehicles-and-engines/final-rule-amendments-and-nonconformance-penalties-model)
  - [🔗 Tampering and defeat devices (US EPA)](https://www.epa.gov/enforcement/epa-fact-sheet-re-aftermarket-defeat-devices-and-tampering)

## Key Concepts
- Exhaust model
- Exhaust temperature management
- Exhaust devices
- Oxidation catalyst
- Particulate filter
- NOx storage catalyst
- SCR catalyst and control
- Dosing control
- Exhaust-gas sensors
- Inducement
- Tampering detection

## Map
```mermaid
flowchart TB
  M["01 · Exhaust model<br/>What is the state of the gas?"] --> T["02 · Temperature<br/>management"]
  V["03 · Exhaust devices<br/>09 · Exhaust gas sensors"] --> M
  subgraph L["Along the exhaust line"]
    direction LR
    O["04 · Oxidation<br/>catalyst"] --> F["05 · Particulate<br/>filter"]
    F --> S["07 · SCR catalyst"]
    N["06 · NOx storage<br/>catalyst"]
    D["08 · Dosing"] --> S
  end
  T --> L
  L --> Y["10 · Inducement<br/>11 · Tampering detection"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef law fill:#e6d9ff,color:#302448
  class M,T,O,F,N,S app
  class V ecu
  class D cdd
  class Y law
```
*Model and sensors describe the gas, the devices clean it, and the last two notes explain why the law also looks at the user. Notes 06 and 07 are two alternatives for NOx.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Part 1 with chemistry, physics and public law carries the weight.
Part 2 is short on purpose: it names packages, their purpose and kinds of building blocks only.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Exhaust model](01_learning/01_exhaust_model.md) · [practice](04_practice/01_exhaust_model.toml) | `01_learning/01_exhaust_model.md` | reviewed |
| 02 | [Exhaust temperature management](01_learning/02_exhaust_temperature_management.md) · [practice](04_practice/02_exhaust_temperature_management.toml) | `01_learning/02_exhaust_temperature_management.md` | reviewed |
| 03 | [Exhaust devices](01_learning/03_exhaust_devices.md) · [practice](04_practice/03_exhaust_devices.toml) | `01_learning/03_exhaust_devices.md` | reviewed |
| 04 | [Oxidation catalyst](01_learning/04_oxidation_catalyst.md) · [practice](04_practice/04_oxidation_catalyst.toml) | `01_learning/04_oxidation_catalyst.md` | reviewed |
| 05 | [Particulate filter](01_learning/05_particulate_filter.md) · [practice](04_practice/05_particulate_filter.toml) | `01_learning/05_particulate_filter.md` | reviewed |
| 06 | [NOx storage catalyst](01_learning/06_nox_storage_catalyst.md) · [practice](04_practice/06_nox_storage_catalyst.toml) | `01_learning/06_nox_storage_catalyst.md` | reviewed |
| 07 | [SCR catalyst and control](01_learning/07_scr_catalyst_and_control.md) · [practice](04_practice/07_scr_catalyst_and_control.toml) | `01_learning/07_scr_catalyst_and_control.md` | reviewed |
| 08 | [Dosing control](01_learning/08_dosing_control.md) · [practice](04_practice/08_dosing_control.toml) | `01_learning/08_dosing_control.md` | reviewed |
| 09 | [Exhaust gas sensors](01_learning/09_exhaust_gas_sensors.md) · [practice](04_practice/09_exhaust_gas_sensors.toml) | `01_learning/09_exhaust_gas_sensors.md` | reviewed |
| 10 | [Inducement](01_learning/10_inducement.md) · [practice](04_practice/10_inducement.toml) | `01_learning/10_inducement.md` | reviewed |
| 11 | [Tampering detection](01_learning/11_tampering_detection.md) · [practice](04_practice/11_tampering_detection.toml) | `01_learning/11_tampering_detection.md` | reviewed |

## In the Reference Package
- `NeoExhMod`, `NeoExhMgT`, `NeoExhDvP`, `NeoExhDvT`, `NeoOxiCat`, `NeoPFlt`, `NeoNSC`, `NeoSCRCat`, `NeoSCRCtl`, `NeoSCRDev`, `NeoDnoxCtl`, `NeoDosCpt`, `NeoEGSDia`, `NeoEGSPM`, `NeoEGSPrepn`, `NeoHEGN`, `NeoIndcMngt`, `NeoEGTaDet`.
- Package pages: [NeoExhMod](../../18_Package-Atlas/04_Exhaust-System/), [NeoPFlt](../../18_Package-Atlas/04_Exhaust-System/), [NeoSCRCtl](../../18_Package-Atlas/04_Exhaust-System/), [NeoDnoxCtl](../../18_Package-Atlas/04_Exhaust-System/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
