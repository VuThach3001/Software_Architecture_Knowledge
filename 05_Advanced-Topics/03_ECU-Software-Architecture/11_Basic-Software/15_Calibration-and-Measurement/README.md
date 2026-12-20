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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Calibration support package tour | `01_learning/01_calibration_support_package_tour.md` | planned |
| 02 | Parameters curves maps | `01_learning/02_parameters_curves_maps.md` | planned |
| 03 | Emulation interface | `01_learning/03_emulation_interface.md` | planned |
| 04 | Overlay RAM and data sets | `01_learning/04_overlay_ram_and_data_sets.md` | planned |
| 05 | Service based bypass | `01_learning/05_service_based_bypass.md` | planned |
| 06 | Hooks based bypass | `01_learning/06_hooks_based_bypass.md` | planned |
| 07 | Calibration wake up | `01_learning/07_calibration_wake_up.md` | planned |

## In the Reference Package
- `NeoCalSup` (emulation drivers, dynamic memory emulation, emulation-chip driver, service-based bypass, calibration wake-up); overlay RAM and data-set flash regions in the memory layout; bypass hooks prepared in the post-build.
- Package pages: [NeoCalSup](../../18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
