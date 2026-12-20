# Workspace Folders

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One page per workspace folder of the reference package: what writes it, what it holds and who reads it.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- generated_intermediates — Build intermediates: file groups, generated sources and headers, objects, linker file.
- configuration_output — Output of the BSW configuration process: configuration code, reports, generated descriptions.
- forwarded_values — Configuration values forwarded from one module's generator to another.
- binaries — Final deliverables: ELF, hex, four A2L variants, two debugger files and the link maps.
- logs — Logs of the configuration process and the build.
- ci_reports — Reports written for continuous integration.
- build_framework_state — Action logs and state of the build framework.
- generator_classes_and_accessors — Compiled generators and typed configuration-value accessors.
- ide_settings — Workbench project settings.
- root_files — Tool pinning, component list, project properties and build log at the workspace root.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Generated intermediates | `01_learning/01_generated_intermediates.md` | planned |
| 02 | Configuration output | `01_learning/02_configuration_output.md` | planned |
| 03 | Forwarded values | `01_learning/03_forwarded_values.md` | planned |
| 04 | Binaries | `01_learning/04_binaries.md` | planned |
| 05 | Logs | `01_learning/05_logs.md` | planned |
| 06 | CI reports | `01_learning/06_ci_reports.md` | planned |
| 07 | Build framework state | `01_learning/07_build_framework_state.md` | planned |
| 08 | Generator classes and accessors | `01_learning/08_generator_classes_and_accessors.md` | planned |
| 09 | IDE settings | `01_learning/09_ide_settings.md` | planned |
| 10 | Root files | `01_learning/10_root_files.md` | planned |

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

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
