# Configuration Process

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The BSW configuration process: how parameter definitions, project values and build-action manifests drive the generators that write every module's configuration code before compilation starts.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_TPS_ECUConfiguration.pdf` — MethodologyAndTemplates (R19-11)
  - `AUTOSAR_TPS_BSWModuleDescriptionTemplate.pdf` — MethodologyAndTemplates (R19-11)

## Key Concepts
- Parameter definitions and rules (`*_EcucParamDef_confrules.arxml`)
- Project values (`NeoConf/<Pkg>/<Module>/*_EcucValues.arxml`)
- Build-action manifests (`*.neobam`, `*_NEOBAM.arxml`)
- Action phase names: Register, SetGlobals, Prepare, Forward, Validate, Generate, Export (they interleave in a run; data dependencies set the order)
- Forwarded values (`_neofwd`)
- Generators: Java with FreeMarker, Xpand/Xtend workflows, Perl
- Typed accessors (`.accessors`)
- Output: `*_Cfg.c/h`, `*_PBcfg.c`, `*_Lcfg.c`, reports
- Phase names are roles, not stages: actions run when the data they read exists, so phases interleave over the whole run
- Symbolic names: generators publish assigned ids as `#define`s named after the container
- Completed values (`*_EcucValuesPro.arxml`): merged configuration with defaults filled in

## Map
```mermaid
flowchart LR
    N01["Parameter definitions and rules"] --> N02["Project values per module"]
    N02 --> N03["Build action manifests"]
    N03 --> N04["Action phases register to generate"]
    N04 --> N05["Forwarding values between modules"]
    N04 --> N06["Generators and templates"]
    N07["Typed accessors"] --> N05
    N07 --> N06
    N06 --> N08["Generated configuration code and reports"]
    N05 --> N08
```
*Definitions and values are the input, manifests and phases the control, forwarders and generators the work, and `_neoout` the result.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Parameter definitions and rules](01_learning/01_parameter_definitions_and_rules.md) · [practice](04_practice/01_parameter_definitions_and_rules.toml) | `01_learning/01_parameter_definitions_and_rules.md` | reviewed |
| 02 | [Project values per module](01_learning/02_project_values_per_module.md) · [practice](04_practice/02_project_values_per_module.toml) | `01_learning/02_project_values_per_module.md` | reviewed |
| 03 | [Build action manifests](01_learning/03_build_action_manifests.md) · [practice](04_practice/03_build_action_manifests.toml) | `01_learning/03_build_action_manifests.md` | reviewed |
| 04 | [Action phases register to generate](01_learning/04_action_phases_register_to_generate.md) · [practice](04_practice/04_action_phases_register_to_generate.toml) | `01_learning/04_action_phases_register_to_generate.md` | reviewed |
| 05 | [Forwarding values between modules](01_learning/05_forwarding_values_between_modules.md) · [practice](04_practice/05_forwarding_values_between_modules.toml) | `01_learning/05_forwarding_values_between_modules.md` | reviewed |
| 06 | [Generators and templates](01_learning/06_generators_and_templates.md) · [practice](04_practice/06_generators_and_templates.toml) | `01_learning/06_generators_and_templates.md` | reviewed |
| 07 | [Typed accessors](01_learning/07_typed_accessors.md) · [practice](04_practice/07_typed_accessors.toml) | `01_learning/07_typed_accessors.md` | reviewed |
| 08 | [Generated configuration code and reports](01_learning/08_generated_configuration_code_and_reports.md) · [practice](04_practice/08_generated_configuration_code_and_reports.toml) | `01_learning/08_generated_configuration_code_and_reports.md` | reviewed |

## In the Reference Package
- Numbers of NvM blocks in the notes belong to one invented example project.
- One run logs about 750 actions (193 generate, 139 forward, 59 validate, 44 register and others).
- Compiled generators in `.bin`, typed value accessors in `.accessors/ecucvalues`, main log `_neolog/bsw/ConfProcessLog.txt`.
- 187 BSW parameter definition files (179 of them vendor-specific; 358 definition files in all); 399 values files, 186 of them under `NeoConf`.
- 251 manifests (179 `.neobam`, 72 `*_NEOBAM.arxml`) declaring 781 actions; categories: 324 forwarder, 292 generator, 79 validator, 58 all-in-one, 25 exporter.
- `_neofwd/ecuc_configuration_values_fwd.arxml` (68 MB): 132 forwarded module configurations, each container marked with the action that wrote it. Written at the end of phase 1 as a record; phase 2 does not read it.
- `.accessors/ecucvalues`: 218 Java files, one per module, about 659,000 lines; 1,960 compiled generator classes in `.bin`.
- `_neoout`: 7,249 files, among them 105 `_Cfg.c`, 72 `_PBcfg.c`, 3 `_Lcfg.c`, 177 report files, 9 `_EcucValuesPro.arxml`.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
