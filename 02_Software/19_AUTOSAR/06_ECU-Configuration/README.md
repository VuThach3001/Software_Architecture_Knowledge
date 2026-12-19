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
- Parameter definitions and values
- Containers, references, multiplicity
- Vendor-specific module definitions
- Variants in configuration

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Parameter definition and values | `01_learning/01_parameter_definition_and_values.md` | planned |
| 02 | Containers references multiplicity | `01_learning/02_containers_references_multiplicity.md` | planned |
| 03 | Vendor specific module definitions | `01_learning/03_vendor_specific_module_definitions.md` | planned |
| 04 | Variants in configuration | `01_learning/04_variants_in_configuration.md` | planned |

## In the Reference Package
- Definitions as `*_EcucParamDef_confrules.arxml`, project values as `Conf/<Pkg>/<Module>/*_EcucValues.arxml`; see `03_Configuration-Process`.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
