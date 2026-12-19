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
- Project values (`Conf/<Pkg>/<Module>/*_EcucValues.arxml`)
- Build-action manifests (`*.bamf`, `*_BAMF.arxml`)
- Action phases: Register → SetGlobals → Prepare → Forward → Validate → Generate
- Forwarded values (`_fwd`)
- Generators: Java with FreeMarker, Xpand/Xtend workflows, Perl
- Typed accessors (`.accessors`)
- Output: `*_Cfg.c/h`, `*_PBcfg.c`, `*_Lcfg.c`, reports

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Parameter definitions and rules | `01_learning/01_parameter_definitions_and_rules.md` | planned |
| 02 | Project values per module | `01_learning/02_project_values_per_module.md` | planned |
| 03 | Build action manifests | `01_learning/03_build_action_manifests.md` | planned |
| 04 | Action phases register to generate | `01_learning/04_action_phases_register_to_generate.md` | planned |
| 05 | Forwarding values between modules | `01_learning/05_forwarding_values_between_modules.md` | planned |
| 06 | Generators and templates | `01_learning/06_generators_and_templates.md` | planned |
| 07 | Typed accessors | `01_learning/07_typed_accessors.md` | planned |
| 08 | Generated configuration code and reports | `01_learning/08_generated_configuration_code_and_reports.md` | planned |

## In the Reference Package
- About 180 build-action manifests; one run logs about 810 actions (193 generate, 139 forward, 59 validate, 44 register and others).
- Compiled generators in `.bin`, typed value accessors in `.accessors/ecucvalues`, main log `_log/bsw/ConfProcessLog.txt`.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
