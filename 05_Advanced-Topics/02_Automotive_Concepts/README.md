# Automotive Concepts

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package

## Overview
Domain knowledge needed to read engine-control software: engine control basics, the torque structure, exhaust after-treatment, ECU interfaces and calibration access, the monitoring concept and OBD legislation.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
  - [🔗 California OBD II rule, 13 CCR 1968.2 (Cornell Legal Information Institute)](https://www.law.cornell.edu/regulations/california/13-CCR-1968.2)
  - [🔗 Regulation (EU) 2017/1151, Annex XI, on-board diagnostics (UK copy of the EU text)](https://www.legislation.gov.uk/eur/2017/1151/annex/XI)
  - [🔗 Regulation (EC) No 692/2008, Annex XI, repealed on 1 January 2022, only for the older numbers in note 06](https://www.legislation.gov.uk/eur/2008/692/annex/XI)
  - [🔗 Regulation (EU) 2024/1257, "Euro 7"](https://eur-lex.europa.eu/eli/reg/2024/1257/eng)
  - [🔗 ISO 26262-1:2018, functional safety, vocabulary (ISO catalogue page)](https://www.iso.org/standard/68383.html)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_EXP_AIPowertrain.pdf` — ApplicationInterfaces (R19-11)
  - `AUTOSAR_EXP_FunctionalSafetyMeasures.pdf` — Safety (R19-11)
  - `AUTOSAR_SWS_XCP.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_DiagnosticEventManager.pdf` — Diagnostics (R19-11)

## Key Concepts
- Diesel engine control basics
- Torque-based structure
- After-treatment: oxidation catalyst, particulate filter, SCR
- ECU interfaces and calibration access
- Three-level monitoring concept
- OBD legislation

## Map
```mermaid
flowchart TB
  A["01 · Engine control basics<br/>How does fuel become torque?"] --> B["02 · Torque structure<br/>Who may ask for torque?"]
  A --> C["03 · Exhaust after-treatment<br/>What cleans the gas?"]
  A --> D["04 · Interfaces and calibration<br/>How are the values found?"]
  B --> E["05 · Monitoring concept<br/>Is the torque permissible?"]
  C --> F["06 · OBD legislation<br/>Does the cleaning still work?"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef dev fill:#d9f2d9,color:#193c2c
  classDef svc fill:#e6d9ff,color:#302448
  classDef mon fill:#fff3b0,color:#3d3510
  class A,B app
  class C dev
  class D,F svc
  class E mon
```
*All notes use one invented diesel engine at 2,000 rpm. Start with note 01, which defines its numbers.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Note 04 has seven practice items, the others have eight.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Engine control basics](01_learning/01_engine_control_basics.md) · [practice](04_practice/01_engine_control_basics.toml) | `01_learning/01_engine_control_basics.md` | reviewed |
| 02 | [Torque structure](01_learning/02_torque_structure.md) · [practice](04_practice/02_torque_structure.toml) | `01_learning/02_torque_structure.md` | reviewed |
| 03 | [Exhaust after-treatment basics](01_learning/03_exhaust_aftertreatment_basics.md) · [practice](04_practice/03_exhaust_aftertreatment_basics.toml) | `01_learning/03_exhaust_aftertreatment_basics.md` | reviewed |
| 04 | [ECU interfaces and calibration access](01_learning/04_ecu_interfaces_and_calibration_access.md) · [practice](04_practice/04_ecu_interfaces_and_calibration_access.toml) | `01_learning/04_ecu_interfaces_and_calibration_access.md` | reviewed |
| 05 | [Functional safety and the monitoring concept](01_learning/05_functional_safety_monitoring_concept.md) · [practice](04_practice/05_functional_safety_monitoring_concept.toml) | `01_learning/05_functional_safety_monitoring_concept.md` | reviewed |
| 06 | [OBD legislation basics](01_learning/06_obd_legislation_basics.md) · [practice](04_practice/06_obd_legislation_basics.toml) | `01_learning/06_obd_legislation_basics.md` | reviewed |

## In the Reference Package
- Application packages under the combustion-engine and after-treatment clusters; see `03_ECU-Software-Architecture/12_Application-Software` and the Package Atlas.
- Package pages: [NeoCoEng](../03_ECU-Software-Architecture/18_Package-Atlas/05_Engine-and-Torque/), [NeoTCE](../03_ECU-Software-Architecture/18_Package-Atlas/05_Engine-and-Torque/), [NeoMo](../03_ECU-Software-Architecture/18_Package-Atlas/01_Application-Supervisor/), [NeoDiaBas](../03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
