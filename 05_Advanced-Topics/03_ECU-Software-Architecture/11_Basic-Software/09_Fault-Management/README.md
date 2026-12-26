# Fault Management

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Fault management: fault checks, debouncing, event memory and freeze frames, inhibition, ratio monitoring, the AUTOSAR adapter for Dem and FiM, the error tracer and the OBD base services.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_DiagnosticEventManager.pdf` — Diagnostics (R19-11)
  - `AUTOSAR_SWS_FunctionInhibitionManager.pdf` — SystemServices (R19-11)
  - `AUTOSAR_SWS_DefaultErrorTracer.pdf` — SystemServices (R19-11)

## Key Concepts
- Fault-management architecture
- Fault checks
- Debouncing
- Event memory and freeze frames
- Inhibition
- Ratio monitoring
- AUTOSAR adapter for Dem and FiM
- Default error tracer
- OBD base services

## Map
```mermaid
flowchart TB
  A["01 · Architecture"] --> B["02 · Fault checks<br/>What is the state of one fault?"]
  B --> C["03 · Debouncing<br/>Is it a real fault?"]
  C --> D["04 · Event memory<br/>What does the workshop see?"]
  C --> E["05 · Inhibition<br/>Which function must stop?"]
  E --> F["06 · Ratio monitoring<br/>Do the monitors run often enough?"]
  D --> I["09 · OBD base services<br/>What does a tester read?"]
  F --> I
  G["07 · AUTOSAR adapter"] --> B
  G -.-> H["08 · Error tracer<br/>Who called wrongly?"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef other fill:#e0e0e0,color:#222222
  class A,B,C,D,E,F svc
  class I app
  class G,H other
```
*Notes 02 to 05 follow one invented fault check from its first bad sample to its healing.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Note 01 has six practice items, the
other notes have seven each.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Fault management architecture](01_learning/01_fault_management_architecture.md) · [practice](04_practice/01_fault_management_architecture.toml) | `01_learning/01_fault_management_architecture.md` | reviewed |
| 02 | [Fault checks](01_learning/02_fault_checks.md) · [practice](04_practice/02_fault_checks.toml) | `01_learning/02_fault_checks.md` | reviewed |
| 03 | [Debouncing](01_learning/03_debouncing.md) · [practice](04_practice/03_debouncing.toml) | `01_learning/03_debouncing.md` | reviewed |
| 04 | [Event memory and freeze frames](01_learning/04_event_memory_and_freeze_frames.md) · [practice](04_practice/04_event_memory_and_freeze_frames.toml) | `01_learning/04_event_memory_and_freeze_frames.md` | reviewed |
| 05 | [Inhibition](01_learning/05_inhibition.md) · [practice](04_practice/05_inhibition.toml) | `01_learning/05_inhibition.md` | reviewed |
| 06 | [Ratio monitoring](01_learning/06_ratio_monitoring.md) · [practice](04_practice/06_ratio_monitoring.toml) | `01_learning/06_ratio_monitoring.md` | reviewed |
| 07 | [Autosar adapter for DEM and FIM](01_learning/07_autosar_adapter_for_dem_and_fim.md) · [practice](04_practice/07_autosar_adapter_for_dem_and_fim.toml) | `01_learning/07_autosar_adapter_for_dem_and_fim.md` | reviewed |
| 08 | [Default error tracer](01_learning/08_default_error_tracer.md) · [practice](04_practice/08_default_error_tracer.toml) | `01_learning/08_default_error_tracer.md` | reviewed |
| 09 | [OBD base services](01_learning/09_obd_base_services.md) · [practice](04_practice/09_obd_base_services.toml) | `01_learning/09_obd_base_services.md` | reviewed |

## In the Reference Package
- `NeoDSMBas` (fault checks, event memory, inhibition, ratio monitoring, debouncing, Det, adapter headers `dem.h` and `fim.h`), `NeoDSMApl`, `NeoDiaBas`.
- Package pages: [NeoDSMBas](../../18_Package-Atlas/15_System-Services/), [NeoDSMApl](../../18_Package-Atlas/15_System-Services/), [NeoDiaBas](../../18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
