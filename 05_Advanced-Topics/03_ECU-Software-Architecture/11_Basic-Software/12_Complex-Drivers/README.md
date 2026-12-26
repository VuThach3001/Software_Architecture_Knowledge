# Complex Drivers

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Complex drivers for engine-specific hardware: engine position, engine-synchronous control, injector valves, dosing components, solenoid valves and timer-module helpers.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_EXP_CDDDesignAndIntegrationGuideline.pdf` — BSWGeneral (R19-11)

## Key Concepts
- Engine position management
- Engine-synchronous control
- Injector valve driver
- Dosing components
- Solenoid valve adaptation
- Timer-module helper library

## Map
```mermaid
flowchart TB
  A["01 · Engine position<br/>Where is the crankshaft?"] --> B["02 · Engine synchronous control<br/>Which task runs at this angle?"]
  B --> C["03 · Injector valve driver<br/>From an angle to a pulse"]
  A --> E["05 · Solenoid valve adaptation<br/>How does a driver learn a valve?"]
  T["Time tasks"] --> D["04 · Dosing components<br/>Pulses that follow the time"]
  T --> E
  C --> F["06 · Timer helper library<br/>How does the timer get its list?"]
  D --> F
  E --> F
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef os fill:#e0e0e0,color:#222222
  class A,B,C,D,E,F cdd
  class T os
```
*Notes 01, 02 and 03 follow one crank edge up to the output pulse. Notes 04 and 05 show two other actuators, and note 06 the tool that they share.*

## Notes
Each note has seven practice items in `04_practice/`. All numbers in the examples are invented.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Engine position management](01_learning/01_engine_position_management.md) · [practice](04_practice/01_engine_position_management.toml) | `01_learning/01_engine_position_management.md` | reviewed |
| 02 | [Engine synchronous control](01_learning/02_engine_synchronous_control.md) · [practice](04_practice/02_engine_synchronous_control.toml) | `01_learning/02_engine_synchronous_control.md` | reviewed |
| 03 | [Injector valve driver](01_learning/03_injector_valve_driver.md) · [practice](04_practice/03_injector_valve_driver.toml) | `01_learning/03_injector_valve_driver.md` | reviewed |
| 04 | [Dosing components](01_learning/04_dosing_components.md) · [practice](04_practice/04_dosing_components.toml) | `01_learning/04_dosing_components.md` | reviewed |
| 05 | [Solenoid valve adaptation](01_learning/05_solenoid_valve_adaptation.md) · [practice](04_practice/05_solenoid_valve_adaptation.toml) | `01_learning/05_solenoid_valve_adaptation.md` | reviewed |
| 06 | [Timer module helper library](01_learning/06_timer_module_helper_library.md) · [practice](04_practice/06_timer_module_helper_library.toml) | `01_learning/06_timer_module_helper_library.md` | reviewed |

## In the Reference Package
- `NeoEpm`, `NeoESC`, `NeoInjVlv`, `NeoDosCpt`, `NeoESVlv`, `NeoCDShdG`.
- Package pages: [NeoEpm](../../18_Package-Atlas/10_Complex-Drivers/), [NeoESC](../../18_Package-Atlas/01_Application-Supervisor/), [NeoInjVlv](../../18_Package-Atlas/10_Complex-Drivers/), [NeoDosCpt](../../18_Package-Atlas/10_Complex-Drivers/), [NeoESVlv](../../18_Package-Atlas/10_Complex-Drivers/), [NeoCDShdG](../../18_Package-Atlas/10_Complex-Drivers/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
