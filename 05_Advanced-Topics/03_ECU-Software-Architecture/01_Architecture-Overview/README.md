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

## Key Concepts
- Architecture classes: cluster, package, module, group, function component
- Layer map of all packages
- Three kinds of code: static, generated from configuration, generated from models
- Anatomy of a package, a BSW module and an application component
- Header suffix roles
- Where configuration lives (`Conf`, `GConf`, `_out`, `_gen`)
- Naming and prefixes (`rba_`, `rbf_`, `rbm_`)
- Artifact classes in the component list

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | What the reference package is | `01_learning/01_what_the_reference_package_is.md` | planned |
| 02 | Cluster package module group function hierarchy | `01_learning/02_cluster_package_module_group_function_hierarchy.md` | planned |
| 03 | Layer map of all packages | `01_learning/03_layer_map_of_all_packages.md` | planned |
| 04 | Three kinds of code | `01_learning/04_three_kinds_of_code.md` | planned |
| 05 | Anatomy of a package | `01_learning/05_anatomy_of_a_package.md` | planned |
| 06 | Anatomy of a BSW module | `01_learning/06_anatomy_of_a_bsw_module.md` | planned |
| 07 | Anatomy of an application component | `01_learning/07_anatomy_of_an_application_component.md` | planned |
| 08 | Header suffix roles | `01_learning/08_header_suffix_roles.md` | planned |
| 09 | Where configuration lives | `01_learning/09_where_configuration_lives.md` | planned |
| 10 | Naming and prefixes | `01_learning/10_naming_and_prefixes.md` | planned |
| 11 | Artifact classes in the component list | `01_learning/11_artifact_classes_in_the_component_list.md` | planned |

## In the Reference Package
- The workspace root holds one folder per package plus build folders (`_gen`, `_out`, `_bin`, `_fwd`, `_log`).
- The component list `ProjectComponents.json` nests project → about 120 packages → about 1,300 function components → typed artifacts (sources, headers, descriptions, configuration templates, Java generators, build manifests).

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
