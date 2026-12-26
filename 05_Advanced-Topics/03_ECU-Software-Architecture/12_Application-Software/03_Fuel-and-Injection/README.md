# Fuel and Injection

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Fuel and injection: injection pulses, setpoints, corrections and hydraulics, fuel supply and rail pressure, fuel devices.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Injection pulses
- Injection setpoints
- Injection corrections
- Injection hydraulics
- Fuel supply and rail pressure
- Fuel devices

## Map
```mermaid
flowchart TB
  T["Engine coordination<br/>fuel quantity demand"] --> A["01 · Injection system pulses<br/>How is the fuel split?"]
  B["02 · Injection setpoints<br/>Where do the values come from?"] --> A
  A --> D["04 · Injection hydraulics<br/>How long is the valve on?"]
  C["03 · Injection corrections<br/>What makes cylinders equal?"] --> D
  E["05 · Fuel supply<br/>and rail pressure"] --> D
  F["06 · Fuel devices<br/>Which sensor value counts?"]
  D --> V["Injector driver"]
  A -.->|"consumption"| E
  E -.->|"consumption"| F
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  class T,A,B,C,D,E,F app
  class V cdd
```
*One invented example runs through all notes: a demand of 40 mg becomes a pilot and a main injection, and the main injection ends as a pulse of 0.8 ms.*

## Notes
Each note has seven practice items in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Injection system pulses](01_learning/01_injection_system_pulses.md) · [practice](04_practice/01_injection_system_pulses.toml) | `01_learning/01_injection_system_pulses.md` | reviewed |
| 02 | [Injection setpoints](01_learning/02_injection_setpoints.md) · [practice](04_practice/02_injection_setpoints.toml) | `01_learning/02_injection_setpoints.md` | reviewed |
| 03 | [Injection corrections](01_learning/03_injection_corrections.md) · [practice](04_practice/03_injection_corrections.toml) | `01_learning/03_injection_corrections.md` | reviewed |
| 04 | [Injection hydraulics](01_learning/04_injection_hydraulics.md) · [practice](04_practice/04_injection_hydraulics.toml) | `01_learning/04_injection_hydraulics.md` | reviewed |
| 05 | [Fuel supply and rail pressure](01_learning/05_fuel_supply_and_rail_pressure.md) · [practice](04_practice/05_fuel_supply_and_rail_pressure.toml) | `01_learning/05_fuel_supply_and_rail_pressure.md` | reviewed |
| 06 | [Fuel devices](01_learning/06_fuel_devices.md) · [practice](04_practice/06_fuel_devices.toml) | `01_learning/06_fuel_devices.md` | reviewed |

## In the Reference Package
- `NeoInjSys`, `NeoInjSet`, `NeoInjCor`, `NeoInjHyd`, `NeoFlSply`, `NeoFlDev`.
- Package pages: [NeoInjSys](../../18_Package-Atlas/06_Fuel-System/), [NeoInjSet](../../18_Package-Atlas/06_Fuel-System/), [NeoInjCor](../../18_Package-Atlas/06_Fuel-System/), [NeoInjHyd](../../18_Package-Atlas/06_Fuel-System/), [NeoFlSply](../../18_Package-Atlas/06_Fuel-System/), [NeoFlDev](../../18_Package-Atlas/08_Device-Encapsulation/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
