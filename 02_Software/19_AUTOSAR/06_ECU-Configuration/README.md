# ECU Configuration

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Configuring basic software: parameter definitions and values, containers and references, vendor-specific definitions and variants.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ AUTOSAR Basics | AUTOSAR Tutorial | Architecture | Automotive](https://www.youtube.com/watch?v=7b5BY1IAfwY)
  - [🎞️ Introduction to AUTOSAR](https://www.youtube.com/watch?v=NfZI8wvgZPo)
  - [🎞️ Udemy - Autosar Architecture (Learn from Scratch with Demo)](https://www.udemy.com/course/autosar-architecture/)
- 📝 Articles:
  - [📝 OSEK OS Overview](https://www.autosartoday.com/posts/osek_os_overview)
- 🔗 Links:
  - [🔗 AUTOSAR Standards](https://www.autosar.org/standards)
  - [💎 🔗 OSEK/VDX Operating System Specification 2.2.3](https://www.osek-vdx.org/mirror/os223.pdf)
  - [💎 🔗 OSEK/VDX OIL (OSEK Implementation Language) Specification 2.4.1](https://www.osek-vdx.org/mirror/oil241.pdf)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_TPS_ECUConfiguration.pdf` — MethodologyAndTemplates (R19-11)
  - `AUTOSAR_RS_ECUConfiguration.pdf` — MethodologyAndTemplates (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Parameter definitions and values: types, origin, scope, configuration classes, symbolic names
- Containers, references, multiplicity: choice containers, six reference kinds
- Vendor-specific module definitions: refinement rules, `0..0` for unsupported features
- Variants in configuration: system constants, predefined variants, post-build variants

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Parameter definitions and parameter values](01_learning/01_parameter_definition_and_values.md) · [practice](04_practice/01_parameter_definition_and_values.toml) | `01_learning/01_parameter_definition_and_values.md` | reviewed |
| 02 | [Containers, references and multiplicity](01_learning/02_containers_references_multiplicity.md) · [practice](04_practice/02_containers_references_multiplicity.toml) | `01_learning/02_containers_references_multiplicity.md` | reviewed |
| 03 | [Vendor-specific module definitions](01_learning/03_vendor_specific_module_definitions.md) · [practice](04_practice/03_vendor_specific_module_definitions.toml) | `01_learning/03_vendor_specific_module_definitions.md` | reviewed |
| 04 | [Variants in configuration](01_learning/04_variants_in_configuration.md) · [practice](04_practice/04_variants_in_configuration.toml) | `01_learning/04_variants_in_configuration.md` | reviewed |

## Map
```mermaid
flowchart LR
    N1["Parameter definitions and parameter values"] --> N2["Containers, references and multiplicity"]
    N1 --> N3["Vendor-specific module definitions"]
    N2 --> N3
    N1 --> N4["Variants in configuration"]
    N2 --> N4
    classDef gen fill:#fff3b0,stroke:#a89120
    class N1,N2,N3,N4 gen
```
*Start with what a parameter is; containers and references give the structure; vendor definitions and variants build on both.*

## In the Reference Package
- Definitions as `*_EcucParamDef_confrules.arxml`, project values as `NeoConf/<Pkg>/<Module>/*_EcucValues.arxml`; see `03_Configuration-Process`.
- 371 module definitions, none standardized: 94 refine a standardized module, 270 are pure vendor modules; 566 elements, 432 of them standard ones, are kept at upper multiplicity 0.
- The definitions declare about 3,700 containers and 11,800 parameters, mostly pre-compile; the values hold about 84,000 container values, 123,000 textual and 30,000 numerical values.
- About 6,800 variation points, all on system constants (3,965 declared in `NeoGConf`) and mostly bound at code-generation time; no post-build variants are used.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
