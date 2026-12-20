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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Fault management architecture | `01_learning/01_fault_management_architecture.md` | planned |
| 02 | Fault checks | `01_learning/02_fault_checks.md` | planned |
| 03 | Debouncing | `01_learning/03_debouncing.md` | planned |
| 04 | Event memory and freeze frames | `01_learning/04_event_memory_and_freeze_frames.md` | planned |
| 05 | Inhibition | `01_learning/05_inhibition.md` | planned |
| 06 | Ratio monitoring | `01_learning/06_ratio_monitoring.md` | planned |
| 07 | Autosar adapter for DEM and FIM | `01_learning/07_autosar_adapter_for_dem_and_fim.md` | planned |
| 08 | Default error tracer | `01_learning/08_default_error_tracer.md` | planned |
| 09 | OBD base services | `01_learning/09_obd_base_services.md` | planned |

## In the Reference Package
- `NeoDSMBas` (fault checks, event memory, inhibition, ratio monitoring, debouncing, Det, adapter headers `dem.h` and `fim.h`), `NeoDSMApl`, `NeoDiaBas`.
- Package pages: [NeoDSMBas](../../18_Package-Atlas/15_System-Services/), [NeoDSMApl](../../18_Package-Atlas/15_System-Services/), [NeoDiaBas](../../18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
