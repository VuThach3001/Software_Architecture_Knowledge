# Calibration and Measurement

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Calibration support: parameters, curves and maps, the emulation interface, overlay RAM and data sets, service-based and hook-based bypass, calibration wake-up.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_TR_AIMeasurementCalibrationDiagnostics.pdf` — ApplicationInterfaces (R19-11)
  - `AUTOSAR_SWS_XCP.pdf` — Communication (R19-11)

## Key Concepts
- Calibration support package
- Parameters, curves and maps
- Emulation interface
- Overlay RAM and data sets
- Service-based bypass
- Hook-based bypass
- Calibration wake-up

## Map
```mermaid
flowchart LR
  N1["01 Package tour"] --> N2["02 Parameters,<br/>curves and maps"]
  N2 --> N3["03 Emulation<br/>interface"]
  N3 --> N4["04 Overlay RAM<br/>and data sets"]
  N3 --> N5["05 Service-based<br/>bypass"]
  N5 --> N6["06 Hooks-based<br/>bypass"]
  N4 --> N7["07 Calibration<br/>wake-up"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef drv fill:#fff3b0,color:#4a4010
  classDef os fill:#e0e0e0,color:#222222
  class N1,N7 os
  class N2,N3,N4 drv
  class N5,N6 app
```
*Notes 02 to 04 change data. Notes 05 and 06 change behaviour. One invented map goes through all of them.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name):

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Calibration support package tour](01_learning/01_calibration_support_package_tour.md) · [practice](04_practice/01_calibration_support_package_tour.toml) | `01_learning/01_calibration_support_package_tour.md` | reviewed |
| 02 | [Parameters, curves and maps](01_learning/02_parameters_curves_maps.md) · [practice](04_practice/02_parameters_curves_maps.toml) | `01_learning/02_parameters_curves_maps.md` | reviewed |
| 03 | [Emulation interface](01_learning/03_emulation_interface.md) · [practice](04_practice/03_emulation_interface.toml) | `01_learning/03_emulation_interface.md` | reviewed |
| 04 | [Overlay RAM and data sets](01_learning/04_overlay_ram_and_data_sets.md) · [practice](04_practice/04_overlay_ram_and_data_sets.toml) | `01_learning/04_overlay_ram_and_data_sets.md` | reviewed |
| 05 | [Service-based bypass](01_learning/05_service_based_bypass.md) · [practice](04_practice/05_service_based_bypass.toml) | `01_learning/05_service_based_bypass.md` | reviewed |
| 06 | [Hooks-based bypass](01_learning/06_hooks_based_bypass.md) · [practice](04_practice/06_hooks_based_bypass.toml) | `01_learning/06_hooks_based_bypass.md` | reviewed |
| 07 | [Calibration wake-up](01_learning/07_calibration_wake_up.md) · [practice](04_practice/07_calibration_wake_up.toml) | `01_learning/07_calibration_wake_up.md` | reviewed |

## In the Reference Package
- `NeoCalSup` (emulation drivers, dynamic memory emulation, emulation-chip driver, service-based bypass, calibration wake-up); overlay RAM and data-set flash regions in the memory layout.
- Package pages: [NeoCalSup](../../18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
