# Description Formats

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Every file format the build reads or writes, what it describes and which tool consumes it.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_TPS_SoftwareComponentTemplate.pdf` — MethodologyAndTemplates (R19-11)
  - `AUTOSAR_TPS_ECUConfiguration.pdf` — MethodologyAndTemplates (R19-11)

## Key Concepts
- ARXML kinds: component descriptions, BSW module descriptions, parameter definitions, ECU configuration values, ECU extract
- MSR-SW parameter/variable descriptions (`*_pavast.xml`)
- Component configuration data (`*_confdata.xml`) and labels
- System constants and conditions
- A2L (ASAM MCD-2 MC)
- Memory-layout inventory (`.inv`) and linker file
- Templates (`.ftl`, `.xpt`, `*_tpl`) and module metadata (`*_MetaInfo.yaml`)
- Exchange files (`.adx`, `.dcm`)

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | ARXML kinds in the package | `01_learning/01_arxml_kinds_in_the_package.md` | planned |
| 02 | Parameter variable description | `01_learning/02_parameter_variable_description.md` | planned |
| 03 | Component config data and labels | `01_learning/03_component_config_data_and_labels.md` | planned |
| 04 | System constants and conditions | `01_learning/04_system_constants_and_conditions.md` | planned |
| 05 | A2L | `01_learning/05_a2l.md` | planned |
| 06 | Memory layout inventory | `01_learning/06_memory_layout_inventory.md` | planned |
| 07 | Templates and module metadata | `01_learning/07_templates_and_module_metadata.md` | planned |
| 08 | Address and value exchange files | `01_learning/08_address_and_value_exchange_files.md` | planned |

## In the Reference Package
- About 1,500 `*_pavast.xml` files, about 580 ARXML inputs to the RTE generator, about 520 `*_xdidoc.xml` documentation files.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
