# Methodology and Templates

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
How AUTOSAR systems are described and built: the methodology steps, ARXML and the meta-model, and the templates for components, systems, BSW modules and ECU configuration.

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
  - `AUTOSAR_TR_Methodology.pdf` — MethodologyAndTemplates (R19-11)
  - `AUTOSAR_TPS_SoftwareComponentTemplate.pdf` — MethodologyAndTemplates (R19-11)
  - `AUTOSAR_TPS_SystemTemplate.pdf` — MethodologyAndTemplates (R19-11)
  - `AUTOSAR_TPS_BSWModuleDescriptionTemplate.pdf` — MethodologyAndTemplates (R19-11)
  - `AUTOSAR_TPS_ECUConfiguration.pdf` — MethodologyAndTemplates (R19-11)
  - `AUTOSAR_TR_ClassicPlatformReleaseOverview.pdf` — ReleaseDocumentation (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Methodology: system → ECU extract → ECU configuration → code
- ARXML and the meta-model
- Software component template
- System template and ECU extract
- BSW module description template
- ECU configuration template
- Release history 4.0 → R25-11

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Methodology steps | `01_learning/01_methodology_steps.md` | planned |
| 02 | ARXML and meta model | `01_learning/02_arxml_and_meta_model.md` | planned |
| 03 | Software component template | `01_learning/03_software_component_template.md` | planned |
| 04 | System template and ECU extract | `01_learning/04_system_template_and_ecu_extract.md` | planned |
| 05 | BSW module description template | `01_learning/05_bsw_module_description_template.md` | planned |
| 06 | ECU configuration template | `01_learning/06_ecu_configuration_template.md` | planned |
| 07 | Release history 4 0 to r25 | `01_learning/07_release_history_4_0_to_r25.md` | planned |

## In the Reference Package
- The reference package holds component descriptions (`*_SWCD.arxml`), BSW module descriptions (`*_BSWMD.arxml`), parameter definitions and ECU configuration values; its ARXML uses schemas from 4.2.2 to R19-11.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
