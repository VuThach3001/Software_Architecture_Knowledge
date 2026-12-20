# Architecture Overview

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The map before the journey: what the reference package is, how its packages are organised (cluster → package → module → group → function component), which layer each belongs to, and the anatomy all packages share.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_EXP_LayeredSoftwareArchitecture.pdf` — General (R19-11)
  - `AUTOSAR_SWS_BSWGeneral.pdf` — BSWGeneral (R19-11): file structure, prefixes, naming
  - `AUTOSAR_TPS_BSWModuleDescriptionTemplate.pdf`, `AUTOSAR_TPS_SoftwareComponentTemplate.pdf`, `AUTOSAR_TPS_ECUConfiguration.pdf`, `AUTOSAR_TR_Methodology.pdf` — MethodologyAndTemplates (R19-11)

## Key Concepts
- Architecture classes: cluster, package, module, group, function component
- Layer map of all packages
- Three kinds of code: static, generated from configuration, generated from models
- Anatomy of a package, a BSW module and an application component
- Header suffix roles
- Where configuration lives (`NeoConf`, `NeoGConf`, `_neoout`, `_neogen`)
- Naming and prefixes (`neo_`, `neof_`, `neom_`)
- Legacy processes versus AUTOSAR software components
- Artifact classes in the component list

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [What the reference package is](01_learning/01_what_the_reference_package_is.md) · [practice](04_practice/01_what_the_reference_package_is.toml) | `01_learning/01_what_the_reference_package_is.md` | reviewed |
| 02 | [Cluster, package, module, group, function component](01_learning/02_cluster_package_module_group_function_hierarchy.md) · [practice](04_practice/02_cluster_package_module_group_function_hierarchy.toml) | `01_learning/02_cluster_package_module_group_function_hierarchy.md` | reviewed |
| 03 | [Layer map of all packages](01_learning/03_layer_map_of_all_packages.md) · [practice](04_practice/03_layer_map_of_all_packages.toml) | `01_learning/03_layer_map_of_all_packages.md` | reviewed |
| 04 | [Three kinds of code](01_learning/04_three_kinds_of_code.md) · [practice](04_practice/04_three_kinds_of_code.toml) | `01_learning/04_three_kinds_of_code.md` | reviewed |
| 05 | [Anatomy of a package](01_learning/05_anatomy_of_a_package.md) · [practice](04_practice/05_anatomy_of_a_package.toml) | `01_learning/05_anatomy_of_a_package.md` | reviewed |
| 06 | [Anatomy of a BSW module](01_learning/06_anatomy_of_a_bsw_module.md) · [practice](04_practice/06_anatomy_of_a_bsw_module.toml) | `01_learning/06_anatomy_of_a_bsw_module.md` | reviewed |
| 07 | [Anatomy of an application component](01_learning/07_anatomy_of_an_application_component.md) · [practice](04_practice/07_anatomy_of_an_application_component.toml) | `01_learning/07_anatomy_of_an_application_component.md` | reviewed |
| 08 | [Header suffix roles](01_learning/08_header_suffix_roles.md) · [practice](04_practice/08_header_suffix_roles.toml) | `01_learning/08_header_suffix_roles.md` | reviewed |
| 09 | [Where configuration lives](01_learning/09_where_configuration_lives.md) · [practice](04_practice/09_where_configuration_lives.toml) | `01_learning/09_where_configuration_lives.md` | reviewed |
| 10 | [Naming and prefixes](01_learning/10_naming_and_prefixes.md) · [practice](04_practice/10_naming_and_prefixes.toml) | `01_learning/10_naming_and_prefixes.md` | reviewed |
| 11 | [Artifact classes in the component list](01_learning/11_artifact_classes_in_the_component_list.md) · [practice](04_practice/11_artifact_classes_in_the_component_list.toml) | `01_learning/11_artifact_classes_in_the_component_list.md` | reviewed |

## Map
```mermaid
flowchart TB
  N01["01 What the reference package is"] --> N02["02 Cluster, package, module, group, function component"]
  N01 --> N03["03 Layer map of all packages"]
  N01 --> N04["04 Three kinds of code"]
  N02 --> N05["05 Anatomy of a package"]
  N05 --> N06["06 Anatomy of a BSW module"]
  N05 --> N07["07 Anatomy of an application component"]
  N06 --> N08["08 Header suffix roles"]
  N07 --> N08
  N04 --> N09["09 Where configuration lives"]
  N06 --> N09
  N02 --> N10["10 Naming and prefixes"]
  N02 --> N11["11 Artifact classes in the component list"]
  N03 -.-> N10
  N08 -.-> N10
  N09 -.-> N11
```
*Start at 01; 02–04 give the big picture, 05–07 open one package, module and component, 08–11 are the reading keys for names, headers, configuration and the component list.*

## In the Reference Package
- The workspace root holds one folder per package plus build folders (`_neogen`, `_neoout`, `_bin`, `_neofwd`, `_neolog`).
- The component list `ProjectComponents.json` nests project → 141 top-level entries (118 packages of class `NeoBC`) → 142 modules (`NeoMC`) and 223 groups (`NeoGC`) → about 1,300 plain function components (`NeoFC`) plus about 390 BSW modules (`NeoFC-ARB`) and 75 AUTOSAR application parts (`NeoFC-ARA`) → about 24,300 typed artifacts in 119 class codes.
- On disk the hierarchy is flat: one folder per function component inside the package folder; module and package files sit in 261 `__<Name>` container folders.
- Package folders hold about 22,700 files: 5,510 C sources, 4,914 headers, 1,203 ARXML, 1,731 Java generator classes. About 650 C files are ASCET-generated and about 170 Simulink Coder-generated; `NeoCdGen` is the runtime of model code.
- The application is mostly legacy: the application clusters hold about 710 `_neoparvar.xml` descriptions against 23 software-component descriptions; processes are scheduled by `NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched` (100 tasks).
- Configuration: `NeoConf` (88 folders, 58 of them named after a package; 142 `*_EcucValues.arxml`), `NeoGConf` (about 3,970 system constants), `NeoTOOLCONF`, presets and definitions inside packages; the configuration process writes about 7,250 files to `_neoout`.
- Vendor prefixes: about 150 `neo_` module folders, 31 `neof_` (all in `NeoSftyHw`), one `neom_` (`NeoBswLib/neom_RstExtn`).

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
