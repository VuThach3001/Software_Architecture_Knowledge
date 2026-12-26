# Vehicle and Powertrain

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Vehicle and powertrain: powertrain and vehicle coordination, vehicle devices and motion, speed control, driver assistance, electrical supply, thermal system, temperature devices, field-data management.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Powertrain coordination
- Vehicle coordinator
- Vehicle devices
- Vehicle motion
- Speed control
- Driver-assistance interface
- Electrical supply
- Thermal system
- Temperature devices
- Field-data management

## Map
```mermaid
flowchart TB
  D["03 · Vehicle devices<br/>How fast, how steep?"] --> M["04 · Vehicle motion<br/>Which torque at the wheels?"]
  A["06 · Driver assistance<br/>Which acceleration?"] --> M
  M --> P["01 · Powertrain coordination<br/>Which gear, torque, mode?"]
  P --> S["05 · Speed control<br/>Which engine speed?"]
  E["07 · Electrical supply<br/>How much generator work?"] --> S
  T["09 · Temperature devices<br/>How warm?"] --> H["08 · Thermal system<br/>Heat up or cool down?"]
  H --> P
  V["02 · Vehicle coordinator<br/>Which common data?"] --> P
  V --> F["10 · Field data<br/>How was it used?"]
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  classDef eab fill:#d9f2d9,stroke:#4a7a5a,color:#193c2c
  class M,A,P,S,E,H,V,F app
  class D,T eab
```
*From a wish about the movement to the engine speed, with the electrical and thermal systems beside it.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). All notes are drafts:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Powertrain coordination](01_learning/01_powertrain_coordination.md) · [practice](04_practice/01_powertrain_coordination.toml) | `01_learning/01_powertrain_coordination.md` | reviewed |
| 02 | [Vehicle coordinator](01_learning/02_vehicle_coordinator.md) · [practice](04_practice/02_vehicle_coordinator.toml) | `01_learning/02_vehicle_coordinator.md` | reviewed |
| 03 | [Vehicle devices](01_learning/03_vehicle_devices.md) · [practice](04_practice/03_vehicle_devices.toml) | `01_learning/03_vehicle_devices.md` | reviewed |
| 04 | [Vehicle motion](01_learning/04_vehicle_motion.md) · [practice](04_practice/04_vehicle_motion.toml) | `01_learning/04_vehicle_motion.md` | reviewed |
| 05 | [Speed control](01_learning/05_speed_control.md) · [practice](04_practice/05_speed_control.toml) | `01_learning/05_speed_control.md` | reviewed |
| 06 | [Driver assistance interface](01_learning/06_driver_assistance_interface.md) · [practice](04_practice/06_driver_assistance_interface.toml) | `01_learning/06_driver_assistance_interface.md` | reviewed |
| 07 | [Electrical supply](01_learning/07_electrical_supply.md) · [practice](04_practice/07_electrical_supply.toml) | `01_learning/07_electrical_supply.md` | reviewed |
| 08 | [Thermal system](01_learning/08_thermal_system.md) · [practice](04_practice/08_thermal_system.toml) | `01_learning/08_thermal_system.md` | reviewed |
| 09 | [Temperature devices](01_learning/09_temperature_devices.md) · [practice](04_practice/09_temperature_devices.toml) | `01_learning/09_temperature_devices.md` | reviewed |
| 10 | [Field data management](01_learning/10_field_data_management.md) · [practice](04_practice/10_field_data_management.toml) | `01_learning/10_field_data_management.md` | reviewed |

## In the Reference Package
- `NeoPwrTrn`, `NeoVehC`, `NeoVehDev`, `NeoPtDev`, `NeoVehM`, `NeoSpdCtl`, `NeoDrAs`, `NeoElSS`, `NeoElDev`, `NeoThS`, `NeoThDev`, `NeoTDev`, `NeoFieDataMngt`.
- Package pages: [NeoPwrTrn](../../18_Package-Atlas/07_Powertrain-and-Vehicle/), [NeoVehC](../../18_Package-Atlas/07_Powertrain-and-Vehicle/), [NeoSpdCtl](../../18_Package-Atlas/07_Powertrain-and-Vehicle/), [NeoFieDataMngt](../../18_Package-Atlas/07_Powertrain-and-Vehicle/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
