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
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Methodology steps - from system design to ECU executable](01_learning/01_methodology_steps.md) · [practice](04_practice/01_methodology_steps.toml) | `01_learning/01_methodology_steps.md` | reviewed |
| 02 | [ARXML and the meta-model](01_learning/02_arxml_and_meta_model.md) · [practice](04_practice/02_arxml_and_meta_model.toml) | `01_learning/02_arxml_and_meta_model.md` | reviewed |
| 03 | [Software component template](01_learning/03_software_component_template.md) · [practice](04_practice/03_software_component_template.toml) | `01_learning/03_software_component_template.md` | reviewed |
| 04 | [System template and ECU extract](01_learning/04_system_template_and_ecu_extract.md) · [practice](04_practice/04_system_template_and_ecu_extract.toml) | `01_learning/04_system_template_and_ecu_extract.md` | reviewed |
| 05 | [BSW module description template](01_learning/05_bsw_module_description_template.md) · [practice](04_practice/05_bsw_module_description_template.toml) | `01_learning/05_bsw_module_description_template.md` | reviewed |
| 06 | [ECU configuration template](01_learning/06_ecu_configuration_template.md) · [practice](04_practice/06_ecu_configuration_template.toml) | `01_learning/06_ecu_configuration_template.md` | reviewed |
| 07 | [Release history from 4.0 to R25-11](01_learning/07_release_history_4_0_to_r25.md) · [practice](04_practice/07_release_history_4_0_to_r25.toml) | `01_learning/07_release_history_4_0_to_r25.md` | reviewed |

## Map
```mermaid
flowchart LR
    N1["Methodology steps - from system design to ECU executable"] --> N2["ARXML and the meta-model"]
    N2 --> N3["Software component template"]
    N2 --> N4["System template and ECU extract"]
    N2 --> N5["BSW module description template"]
    N3 --> N4
    N4 --> N6["ECU configuration template"]
    N5 --> N6
    N2 --> N7["Release history from 4.0 to R25-11"]
    classDef app fill:#cfe8ff,stroke:#4a7db5
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef gen fill:#fff3b0,stroke:#a89120
    classDef base fill:#e0e0e0,stroke:#666
    class N1,N2 base
    class N3,N4 app
    class N5 srv
    class N6 gen
    class N7 base
```
*Start with the steps and the file format; the three description templates feed the ECU configuration; the release history explains the version mix you meet in real files.*

## In the Reference Package
- The reference package holds component descriptions (`*_SWCD.arxml`), BSW module descriptions (`*_BSWMD.arxml`), parameter definitions and ECU configuration values; its 1,203 ARXML files outside the `_`-prefixed build folders name 19 schema files from `AUTOSAR_4-0-1.xsd` to `AUTOSAR_00052.xsd`, most of them 4.2.2.
- System and ECU extracts are in `NeoConf/__CONFIG` (`config_sys_extr.arxml`, `config_ecu_extr.arxml`); the ECU Extract maps only three signals, the bus matrix arrives as configuration values per bus in `NeoComVeh/NeoComScl_NetMtrx`.
- 120 BSWMD files declare 98 module descriptions and 80 implementations (50 based on 4.2.2, 12 on 4.5.0 = R19-11).
- 371 module definitions, none of them a standardized definition; 788 module configurations in 419 value files.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
