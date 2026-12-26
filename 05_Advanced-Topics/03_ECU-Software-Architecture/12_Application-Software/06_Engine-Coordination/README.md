# Engine Coordination

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Engine coordination: engine coordinator, engine demand, torque coordination and torque model, engine start, mechanics and oil, engine timers.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Engine coordinator
- Engine demand
- Torque coordination
- Torque model
- Engine start
- Engine mechanics and oil
- Engine timers

## Map
```mermaid
flowchart TB
  A["01 · Engine coordinator<br/>Which state, which mode?"] --> C
  B["02 · Engine demand<br/>Who wants what?"] --> C["03 · Torque coordination<br/>Which torque wins?"]
  C --> D["04 · Torque model<br/>How much fuel is that?"]
  E["05 · Engine start<br/>How does it begin?"] --> A
  E --> C
  D -->|"load"| F["06 · Mechanics and oil<br/>What keeps it healthy?"]
  A --> G["07 · Engine timers<br/>How long on, how long off?"]
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  class A,B,C,D,E,F,G app
```
*Notes 02 to 04 follow one torque request. Note 05 shows what happens before it, notes 06 and 07 what runs beside it.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). All notes are drafts:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Engine coordinator](01_learning/01_engine_coordinator.md) · [practice](04_practice/01_engine_coordinator.toml) | `01_learning/01_engine_coordinator.md` | reviewed |
| 02 | [Engine demand](01_learning/02_engine_demand.md) · [practice](04_practice/02_engine_demand.toml) | `01_learning/02_engine_demand.md` | reviewed |
| 03 | [Torque coordination](01_learning/03_torque_coordination.md) · [practice](04_practice/03_torque_coordination.toml) | `01_learning/03_torque_coordination.md` | reviewed |
| 04 | [Torque model](01_learning/04_torque_model.md) · [practice](04_practice/04_torque_model.toml) | `01_learning/04_torque_model.md` | reviewed |
| 05 | [Engine start](01_learning/05_engine_start.md) · [practice](04_practice/05_engine_start.toml) | `01_learning/05_engine_start.md` | reviewed |
| 06 | [Engine mechanics and oil](01_learning/06_engine_mechanics_and_oil.md) · [practice](04_practice/06_engine_mechanics_and_oil.toml) | `01_learning/06_engine_mechanics_and_oil.md` | reviewed |
| 07 | [Engine timers](01_learning/07_engine_timers.md) · [practice](04_practice/07_engine_timers.toml) | `01_learning/07_engine_timers.md` | reviewed |

## In the Reference Package
- `NeoCoEng`, `NeoEngDem`, `NeoTCE`, `NeoTME`, `NeoEngStrt`, `NeoEngM`, `NeoOil`, `NeoEngTmr`.
- Package pages: [NeoCoEng](../../18_Package-Atlas/05_Engine-and-Torque/), [NeoEngDem](../../18_Package-Atlas/05_Engine-and-Torque/), [NeoTCE](../../18_Package-Atlas/05_Engine-and-Torque/), [NeoTME](../../18_Package-Atlas/05_Engine-and-Torque/), [NeoEngStrt](../../18_Package-Atlas/05_Engine-and-Torque/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
