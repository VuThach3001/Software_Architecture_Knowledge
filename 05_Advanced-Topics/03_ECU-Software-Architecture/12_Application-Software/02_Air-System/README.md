# Air System

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The air system: air model, boost-pressure control and setpoint, air sensors.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Air model
- Boost control
- Boost setpoint
- Air sensors

## Map
```mermaid
flowchart LR
  D["Demand"] --> C["03 · Boost setpoint<br/>Which pressure?"]
  C --> B["02 · Boost control<br/>How to reach it?"]
  B --> T["Turbocharger"]
  T --> S["04 · Air sensors<br/>What is the pressure?"]
  S --> B
  S --> A["01 · Air model<br/>How much air is it?"]
  A --> F["Fuel and torque"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef phy fill:#e0e0e0,color:#222222
  class D,C,B,A,F app
  class S ecu
  class T phy
```
*One invented example runs through all four notes: the demand rises, the set point follows, the turbocharger builds up pressure, the sensor reports it and the model gives the air mass.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Air model](01_learning/01_air_model.md) · [practice](04_practice/01_air_model.toml) | `01_learning/01_air_model.md` | reviewed |
| 02 | [Boost control](01_learning/02_boost_control.md) · [practice](04_practice/02_boost_control.toml) | `01_learning/02_boost_control.md` | reviewed |
| 03 | [Boost setpoint](01_learning/03_boost_setpoint.md) · [practice](04_practice/03_boost_setpoint.toml) | `01_learning/03_boost_setpoint.md` | reviewed |
| 04 | [Air sensors](01_learning/04_air_sensors.md) · [practice](04_practice/04_air_sensors.toml) | `01_learning/04_air_sensors.md` | reviewed |

## In the Reference Package
- `NeoAirMod`, `NeoBstCtl`, `NeoBstSet`, `NeoAirSnsr`.
- Package pages: [NeoAirMod](../../18_Package-Atlas/02_Air-System/), [NeoBstCtl](../../18_Package-Atlas/02_Air-System/), [NeoBstSet](../../18_Package-Atlas/02_Air-System/), [NeoAirSnsr](../../18_Package-Atlas/08_Device-Encapsulation/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
