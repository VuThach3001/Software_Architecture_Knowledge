# Integration Recipes

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Step-by-step recipes for the changes an engineer makes most. Each lists the files to touch, the configuration to add, what gets generated and how to verify the result.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Add an application component
- Add a native component
- Add a BSW module configuration
- Add a CAN signal
- Add an NV block
- Add a fault check
- Add a diagnostic service
- Add a calibration parameter
- Add a task or raster
- Integrate a prebuilt library

## Map
```mermaid
flowchart TB
  A["01 · Application component<br/>FanDemo runs"] --> B["02 · Native component<br/>gives its value to a port"]
  A --> D["04 · CAN signal<br/>brings a request"]
  A --> E["05 · NV block<br/>keeps the operating time"]
  A --> F["06 · Fault check<br/>watches the fan"]
  A --> H["08 · Calibration parameter<br/>sets the duty"]
  A --> I["09 · Task or raster<br/>runs the controller"]
  E --> G["07 · Diagnostic service<br/>reads the operating time"]
  C["03 · BSW module configuration<br/>reads the fan speed"] --> F
  J["10 · Prebuilt library<br/>brings a controller"] --> I
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  classDef os fill:#e0e0e0,color:#222222
  class A,B,F,H,J app
  class C,D,E,G svc
  class I os
```
*One invented function, FanDemo, grows through the ten recipes. Start with note 01. After it, each recipe can be read alone.*

## Notes
The recipes are derived from existing examples in the reference package and were not executed. FanDemo and all its
names, ids and numbers are invented. Each note has seven practice items in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Add an application component](01_learning/01_add_an_application_component.md) · [practice](04_practice/01_add_an_application_component.toml) | `01_learning/01_add_an_application_component.md` | reviewed |
| 02 | [Add a native component](01_learning/02_add_a_native_component.md) · [practice](04_practice/02_add_a_native_component.toml) | `01_learning/02_add_a_native_component.md` | reviewed |
| 03 | [Add a BSW module configuration](01_learning/03_add_a_bsw_module_configuration.md) · [practice](04_practice/03_add_a_bsw_module_configuration.toml) | `01_learning/03_add_a_bsw_module_configuration.md` | reviewed |
| 04 | [Add a CAN signal](01_learning/04_add_a_can_signal.md) · [practice](04_practice/04_add_a_can_signal.toml) | `01_learning/04_add_a_can_signal.md` | reviewed |
| 05 | [Add an NV block](01_learning/05_add_an_nv_block.md) · [practice](04_practice/05_add_an_nv_block.toml) | `01_learning/05_add_an_nv_block.md` | reviewed |
| 06 | [Add a fault check](01_learning/06_add_a_fault_check.md) · [practice](04_practice/06_add_a_fault_check.toml) | `01_learning/06_add_a_fault_check.md` | reviewed |
| 07 | [Add a diagnostic service](01_learning/07_add_a_diagnostic_service.md) · [practice](04_practice/07_add_a_diagnostic_service.toml) | `01_learning/07_add_a_diagnostic_service.md` | reviewed |
| 08 | [Add a calibration parameter](01_learning/08_add_a_calibration_parameter.md) · [practice](04_practice/08_add_a_calibration_parameter.toml) | `01_learning/08_add_a_calibration_parameter.md` | reviewed |
| 09 | [Add a task or raster](01_learning/09_add_a_task_or_raster.md) · [practice](04_practice/09_add_a_task_or_raster.toml) | `01_learning/09_add_a_task_or_raster.md` | reviewed |
| 10 | [Integrate a prebuilt library](01_learning/10_integrate_a_prebuilt_library.md) · [practice](04_practice/10_integrate_a_prebuilt_library.toml) | `01_learning/10_integrate_a_prebuilt_library.md` | reviewed |

## In the Reference Package
- Builds on the configuration process, code generation and RTE units.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
