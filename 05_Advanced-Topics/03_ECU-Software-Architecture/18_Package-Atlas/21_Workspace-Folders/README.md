# Workspace Folders

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One page per workspace folder of the reference package: what writes it, what it holds and who reads it.

These folders are not packages. Tools write most of them, so the important questions are different: may I edit this file, may I delete the folder, and what must be
built again? The order of the build is in [Workspace and Build Pipeline](../../02_Workspace-and-Build-Pipeline/README.md),
[Configuration Process](../../03_Configuration-Process/README.md) and [Post-Build](../../07_Post-Build/README.md).

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- generated_intermediates — Intermediates of the software build: generated sources and headers, objects, linker files, one working folder per stage.
- configuration_output — Output of the BSW configuration process: configuration code, reports, generated descriptions.
- forwarded_values — The converted process schedule, and a record of all values that one module forwarded to another.
- binaries — Results of the software build: ELF, hex, A2L files, debugger files and link maps, and a model for the checks.
- logs — Logs of the configuration process, the software build and the checks after it.
- ci_reports — Reports about the source for continuous integration: comparison with the platform, variants, unused switches.
- build_framework_state — Action logs and state of the build framework.
- generator_classes_and_accessors — Compiled Java generators, and typed Java classes for the configuration values.
- ide_settings — Project files and settings of the workbench and of the build tool.
- root_files — Tool pinning, component list, project properties, workspace database and build log at the workspace root.

## Map
```mermaid
flowchart LR
  R["Root files<br/>lists, tool versions"] --> P1["Phase 1<br/>configuration process"]
  FW["_neofwd<br/>converted schedule"] --> P1
  A[".accessors"] --> P1
  P1 --> O["_neoout"]
  O --> P2["Phase 2<br/>software build"]
  P2 --> G["_neogen"]
  G --> P2
  P2 --> B["_bin"]
  B --> C["Checks after<br/>the build"]
  P1 --> L["_neolog,<br/>.buildframework"]
  P2 --> L
  C --> L
  classDef gen fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class R,FW,A inp
  class O,G,B,L gen
  class P1,P2,C oth
```
*Follow the arrows from left to right: `_neoout` connects the two phases, `_neogen` is used inside phase 2, and `_bin` is the exit. `_ci`, `.bin` and the IDE settings lie beside this chain.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [_neogen — the working folder of the software build](01_learning/01_generated_intermediates.md) · [practice](04_practice/01_generated_intermediates.toml) | `01_learning/01_generated_intermediates.md` | reviewed |
| 02 | [_neoout — what the configuration process produced](01_learning/02_configuration_output.md) · [practice](04_practice/02_configuration_output.toml) | `01_learning/02_configuration_output.md` | reviewed |
| 03 | [_neofwd — the converted schedule and the record of forwarded values](01_learning/03_forwarded_values.md) · [practice](04_practice/03_forwarded_values.toml) | `01_learning/03_forwarded_values.md` | reviewed |
| 04 | [_bin — the results that leave the build](01_learning/04_binaries.md) · [practice](04_practice/04_binaries.toml) | `01_learning/04_binaries.md` | reviewed |
| 05 | [_neolog — which log answers which question](01_learning/05_logs.md) · [practice](04_practice/05_logs.toml) | `01_learning/05_logs.md` | reviewed |
| 06 | [_ci — reports about the source, made by the build server](01_learning/06_ci_reports.md) · [practice](04_practice/06_ci_reports.toml) | `01_learning/06_ci_reports.md` | reviewed |
| 07 | [.buildframework — the memory of the build framework](01_learning/07_build_framework_state.md) · [practice](04_practice/07_build_framework_state.toml) | `01_learning/07_build_framework_state.md` | reviewed |
| 08 | [.bin and .accessors — Java classes around the generators](01_learning/08_generator_classes_and_accessors.md) · [practice](04_practice/08_generator_classes_and_accessors.toml) | `01_learning/08_generator_classes_and_accessors.md` | reviewed |
| 09 | [Project files of the workbench and the build tool](01_learning/09_ide_settings.md) · [practice](04_practice/09_ide_settings.toml) | `01_learning/09_ide_settings.md` | reviewed |
| 10 | [Root files — what is delivered, which tools, what happened](01_learning/10_root_files.md) · [practice](04_practice/10_root_files.toml) | `01_learning/10_root_files.md` | reviewed |

### Who writes it, and may I touch it?
| Folder | Who writes it | Build stage | Who reads it | Edit? | Delete? What must be built again |
|---|---|---|---|---|---|
| `_neogen` | Software build, model export | Phase 2, all stages; after the build | Later stages of phase 2 | No | Yes: phase 2 |
| `_neoout` | Generators of the modules | Phase 1 | Later actions of phase 1, phase 2, people | No | Yes: phase 1, then phase 2 |
| `_neofwd` | Schedule converter, configuration framework | Before phase 1, and at its end | Phase 1 (schedule), people (record) | No | Yes: converter, phase 1, then phase 2 |
| `_bin` | Software build, model export | Phase 2: `coreproc`, link, `asap2`, `exectarget`; after the build | Later stages of phase 2, flash tool, calibration tool, debugger, checks | No | Yes, after a backup: phase 2 |
| `_neolog` | All tools | All | People, build server | No | Yes, but the evidence is lost. An incremental build may repeat actions (to verify). |
| `_ci` | Jobs of the build server | Beside the build | People | No | Yes: nothing, only repeat the check |
| `.buildframework` | Build framework | Phase 1 and phase 2 | The framework, people (logs) | No | Better not: rebuild of both phases |
| `.accessors` | Workbench | Before the first action of phase 1 | Java generators | No | Yes: phase 1 writes it again |
| `.bin` | Java builder of the workbench | When the workbench compiles | Workbench | No | Let the workbench compile again before phase 1. If phase 1 needs the folder is open (to verify). |
| IDE settings | Workbench, build tool | When a tool opens the workspace | The same tools | Only with the tool | Project files: better not. Metadata folder: yes |
| Root files | Configuration management, build server, build | Before, during and after the build | Start of the build, people | Only the pin file, as a planned change | Logs: yes. Pin file and databases: no |

After you deleted something by hand, start a **rebuild** and not an incremental build. The framework and the workspace database still remember the old files.

### Which folder do I open?
| Problem | Open first |
|---|---|
| The build failed | `build.log` in the root folder, from the end; then `_neolog` |
| An action of phase 1 failed | `.buildframework/default/actionLogging` |
| A module uses an unexpected value | `_neoout`, the report of the module |
| Nobody wrote this container | `_neofwd`, the record of forwarded values |
| A header is missing or old | `_neogen/neobuild/filegroup/includes` |
| A section lies in the wrong memory | `_neogen/neobuild/module/build`, then the map file in `_bin` |
| A label is missing in the calibration tool | `_bin`, the A2L files; then `_neogen/neobuild/module/asap2` |
| A Java generator does not know a parameter | `.accessors/ecucvalues` |
| Another tool version was used | The pin file in the root folder, `_neolog/neobuild/tool_vers.log` |
| How far is the project from the platform? | `_ci/NeoDiffStats` |

## In the Reference Package
- Layer: workspace.
- `generated_intermediates`: – module folders; folder of the workspace.
- `configuration_output`: – module folders; folder of the workspace.
- `forwarded_values`: – module folders; folder of the workspace.
- `binaries`: – module folders; folder of the workspace.
- `logs`: – module folders; folder of the workspace.
- `ci_reports`: – module folders; folder of the workspace.
- `build_framework_state`: – module folders; folder of the workspace.
- `generator_classes_and_accessors`: – module folders; folder of the workspace.
- `ide_settings`: – module folders; folder of the workspace.
- `root_files`: – module folders; folder of the workspace.
- Package pages: [generated_intermediates](01_learning/01_generated_intermediates.md), [configuration_output](01_learning/02_configuration_output.md), [forwarded_values](01_learning/03_forwarded_values.md), [binaries](01_learning/04_binaries.md), [logs](01_learning/05_logs.md), [ci_reports](01_learning/06_ci_reports.md), [build_framework_state](01_learning/07_build_framework_state.md), [generator_classes_and_accessors](01_learning/08_generator_classes_and_accessors.md), [ide_settings](01_learning/09_ide_settings.md), [root_files](01_learning/10_root_files.md).

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
