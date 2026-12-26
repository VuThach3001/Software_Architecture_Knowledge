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

## Map
```mermaid
flowchart TB
  A["01 · Three levels<br/>Who checks whom?"] --> B["02 · Function monitoring<br/>Is the output allowed?"]
  A --> C["03 · Controller monitoring<br/>Can the controller be trusted?"]
  C --> E["05 · Hardware safety tests"]
  C --> G["07 · Program-flow check"]
  C --> F["06 · MPU context wrapper"]
  C --> H["08 · Shut-off paths"]
  D["04 · Watchdog manager<br/>and interface"] -.->|"stands beside the levels"| C
  B -->|"leaves marks"| G
  classDef mon fill:#fff3b0,color:#3d3510
  classDef ctl fill:#d9f2d9,color:#193c2c
  classDef svc fill:#e6d9ff,color:#302448
  class B mon
  class C,E,F,G,H ctl
  class D svc
```
*Start with note 01. One invented heater goes through all notes: its power is computed, checked again, and the checker is checked too.*

> [!NOTE]
> These notes describe structure, files, generation and scheduling. Real limits, times, test values and reactions are left out on purpose. All numbers in the examples are invented.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name):

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Three-level monitoring in the package](01_learning/01_three_level_monitoring_in_the_package.md) · [practice](04_practice/01_three_level_monitoring_in_the_package.toml) | `01_learning/01_three_level_monitoring_in_the_package.md` | reviewed |
| 02 | [Function monitoring](01_learning/02_function_monitoring.md) · [practice](04_practice/02_function_monitoring.toml) | `01_learning/02_function_monitoring.md` | reviewed |
| 03 | [Controller monitoring](01_learning/03_controller_monitoring.md) · [practice](04_practice/03_controller_monitoring.toml) | `01_learning/03_controller_monitoring.md` | reviewed |
| 04 | [Watchdog manager and interface](01_learning/04_watchdog_manager_and_interface.md) · [practice](04_practice/04_watchdog_manager_and_interface.toml) | `01_learning/04_watchdog_manager_and_interface.md` | reviewed |
| 05 | [Hardware safety tests](01_learning/05_hardware_safety_tests.md) · [practice](04_practice/05_hardware_safety_tests.toml) | `01_learning/05_hardware_safety_tests.md` | reviewed |
| 06 | [MPU context wrapper](01_learning/06_mpu_context_wrapper.md) · [practice](04_practice/06_mpu_context_wrapper.toml) | `01_learning/06_mpu_context_wrapper.md` | reviewed |
| 07 | [Program-flow check](01_learning/07_program_flow_check.md) · [practice](04_practice/07_program_flow_check.toml) | `01_learning/07_program_flow_check.md` | reviewed |
| 08 | [Shut-off paths](01_learning/08_shut_off_paths.md) · [practice](04_practice/08_shut_off_paths.toml) | `01_learning/08_shut_off_paths.md` | reviewed |

## In the Reference Package
- `NeoMo` (function monitoring), `NeoWdgS`, `NeoWdgSApl`, `NeoSftyHw` (`neof_NeoSftyHw_*`: hardware tests, MPU context wrapper, program-flow checks, shut-off paths).
- Package pages: [NeoMo](../../18_Package-Atlas/01_Application-Supervisor/), [NeoWdgS](../../18_Package-Atlas/15_System-Services/), [NeoWdgSApl](../../18_Package-Atlas/15_System-Services/), [NeoSftyHw](../../18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
