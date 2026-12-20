# Safety

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Safety mechanisms: the three-level monitoring concept, function and controller monitoring, watchdog manager and interface, hardware safety tests, the MPU context wrapper, program-flow checks and shut-off paths.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_WatchdogManager.pdf` — Safety (R19-11)
  - `AUTOSAR_EXP_FunctionalSafetyMeasures.pdf` — Safety (R19-11)

## Key Concepts
- Three-level monitoring
- Function monitoring
- Controller monitoring
- Watchdog manager and interface
- Hardware safety tests
- MPU context wrapper
- Program-flow check
- Shut-off paths

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Three level monitoring in the package | `01_learning/01_three_level_monitoring_in_the_package.md` | planned |
| 02 | Function monitoring | `01_learning/02_function_monitoring.md` | planned |
| 03 | Controller monitoring | `01_learning/03_controller_monitoring.md` | planned |
| 04 | Watchdog manager and interface | `01_learning/04_watchdog_manager_and_interface.md` | planned |
| 05 | Hardware safety tests | `01_learning/05_hardware_safety_tests.md` | planned |
| 06 | MPU context wrapper | `01_learning/06_mpu_context_wrapper.md` | planned |
| 07 | Program flow check | `01_learning/07_program_flow_check.md` | planned |
| 08 | Shut off paths | `01_learning/08_shut_off_paths.md` | planned |

## In the Reference Package
- `NeoMo` (function and controller monitoring), `NeoWdgS`, `NeoWdgSApl`, `NeoSftyHw` (`neof_NeoSftyHw_*`: hardware tests, MPU context wrapper, program-flow checks, shut-off paths, external watchdog).
- Package pages: [NeoMo](../../18_Package-Atlas/01_Application-Supervisor/), [NeoWdgS](../../18_Package-Atlas/15_System-Services/), [NeoWdgSApl](../../18_Package-Atlas/15_System-Services/), [NeoSftyHw](../../18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
