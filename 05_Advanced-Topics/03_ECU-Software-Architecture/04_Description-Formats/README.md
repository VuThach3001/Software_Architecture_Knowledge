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
  - `AUTOSAR_TPS_GenericStructureTemplate.pdf` — MethodologyAndTemplates (R19-11): variant handling, system constants, build-action manifest
  - `AUTOSAR_TPS_BSWModuleDescriptionTemplate.pdf` — MethodologyAndTemplates (R19-11)
  - `AUTOSAR_SWS_RTE.pdf` — RTE (R19-11): 4.2.9.4 McSupportData

## Key Concepts
- ARXML kinds: component descriptions, BSW module descriptions, parameter definitions, ECU configuration values, ECU extract
- MSR-SW parameter/variable descriptions (`*_neoparvar.xml`); `SwDataDefProps` as their AUTOSAR heir
- Component configuration data (`*_confdata.xml`) and labels
- System constants and conditions
- A2L (ASAM MCD-2 MC)
- Memory-layout inventory (`.inv`) and linker file
- Templates (`.ftl`, `.xpt`, `*_tpl`) and module metadata (`*_MetaInfo.yaml`)
- Exchange files (`.adx`, `.dcm`) and the Intel HEX image

## Map
```mermaid
flowchart LR
    N01["ARXML kinds in the package"] --> N04["System constants and conditions"]
    N02["Parameter variable description"] --> N04
    N03["Component config data and labels"] --> N04
    N02 --> N05["A2L"]
    N03 --> N05
    N01 --> N05
    N07["Templates and module metadata"] --> N01
    N06["Memory layout inventory"] --> N08["Address and value exchange files"]
    N05 --> N08
```
*Start with note 01 (it holds the topic's animated map); 02–04 are the description side, 05 and 08 the calibration deliverables, 06 and 07 the build's own inputs.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [ARXML kinds in the package](01_learning/01_arxml_kinds_in_the_package.md) · [practice](04_practice/01_arxml_kinds_in_the_package.toml) | `01_learning/01_arxml_kinds_in_the_package.md` | reviewed |
| 02 | [Parameter variable description](01_learning/02_parameter_variable_description.md) · [practice](04_practice/02_parameter_variable_description.toml) | `01_learning/02_parameter_variable_description.md` | reviewed |
| 03 | [Component config data and labels](01_learning/03_component_config_data_and_labels.md) · [practice](04_practice/03_component_config_data_and_labels.toml) | `01_learning/03_component_config_data_and_labels.md` | reviewed |
| 04 | [System constants and conditions](01_learning/04_system_constants_and_conditions.md) · [practice](04_practice/04_system_constants_and_conditions.toml) | `01_learning/04_system_constants_and_conditions.md` | reviewed |
| 05 | [A2L](01_learning/05_a2l.md) · [practice](04_practice/05_a2l.toml) | `01_learning/05_a2l.md` | reviewed |
| 06 | [Memory layout inventory](01_learning/06_memory_layout_inventory.md) · [practice](04_practice/06_memory_layout_inventory.toml) | `01_learning/06_memory_layout_inventory.md` | reviewed |
| 07 | [Templates and module metadata](01_learning/07_templates_and_module_metadata.md) · [practice](04_practice/07_templates_and_module_metadata.toml) | `01_learning/07_templates_and_module_metadata.md` | reviewed |
| 08 | [Address and value exchange files](01_learning/08_address_and_value_exchange_files.md) · [practice](04_practice/08_address_and_value_exchange_files.toml) | `01_learning/08_address_and_value_exchange_files.md` | reviewed |

## In the Reference Package
- ARXML: 1,618 files outside `_neogen`/`_neolog` (1,203 in packages, 413 in `_neoout`, 2 in `_neofwd`); in the packages 369 files hold parameter definitions, 419 values, 98 BSW module descriptions, 74 build-action manifests, 45 execution-order constraints; ECU extract `NeoConf/__CONFIG/config_ecu_extr.arxml`.
- MSR-SW descriptions: 1,555 `*_neoparvar.xml` (98 packages) plus 525 generated into `_neoout`; 1,330 `*_confdata.xml` (an `OS` domain in 869, `DSM` in 288); 1,156 diagnostic `*_neospecdata`/`*_neospecdoc`/`*_xdd*` files.
- System constants: 49,746 declared in neoparvar files, 61,231 guarded definitions of 27,625 names in 1,506 generated `_dat.h`; 6,805 variation points in the package ARXML, mostly bound at code-generation time.
- A2L (ASAP2 1.60, ~95 MB): 113,534 characteristics, 78,944 measurements; the internal A2L has 4,728 more characteristics, exactly those on the deletion lists.
- Memory layout: `NeoConf/NeoBswLib/neo_MemLay/group.inv` and `locate.inv` → `rel_linker_cmd.lcf` / `prj_linker_cmd.lcf` (65,397 / 105,849 lines).
- Templates: 954 `.xpt`, 583 `.ext`, 717 `.ftl`, 220 `.h_tpl`, 141 `.c_tpl`; 119 `*_MetaInfo.yaml`.
- Exchange files: `.adx` label maps (16 listed for the A2L step), an ELF-derived ADX with 1.08 million symbols and the merged one with 1.16 million; 3 `.dcm` value files; the Intel HEX deliverable with 516,352 records.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
