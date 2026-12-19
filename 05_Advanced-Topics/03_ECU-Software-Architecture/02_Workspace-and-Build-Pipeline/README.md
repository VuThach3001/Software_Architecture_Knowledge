# Workspace and Build Pipeline

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
How the workspace turns roughly ten thousand source and description files into one flashable hex, one A2L and one ELF: the two build phases, every stage in order, the folders each stage writes and how to read the logs.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_TR_Methodology.pdf` — MethodologyAndTemplates (R19-11)

## Key Concepts
- Two phases: BSW configuration process, then software build
- Stage order: configure → core processing → RTE generation → data and A2L → OS post-processing → compile → link → post-build
- Workspace folders and which stage writes them
- Build logs and failure triage
- Component versions and tool pinning

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [From sources to a flashable image](01_learning/01_from_sources_to_a_flashable_image.md) · [practice](04_practice/01_from_sources_to_a_flashable_image.toml) | `01_learning/01_from_sources_to_a_flashable_image.md` | draft |
| 02 | Workspace folders | `01_learning/02_workspace_folders.md` | planned |
| 03 | Two phase build | `01_learning/03_two_phase_build.md` | planned |
| 04 | Build stages in order | `01_learning/04_build_stages_in_order.md` | planned |
| 05 | Build logs and failure triage | `01_learning/05_build_logs_and_failure_triage.md` | planned |
| 06 | Component list and versions | `01_learning/06_component_list_and_versions.md` | planned |
| 07 | Project tool pinning | `01_learning/07_project_tool_pinning.md` | planned |

## In the Reference Package
- Root files: tool pinning (a tools `.ini` file and `proj_properties.txt`), component list (`ProjectComponents.json`), build log (`build.log`, about 570,000 lines).
- Folders: `.buildframework` (action logs), `_out` (configuration output), `_fwd` (forwarded values), `_gen/swb` (build intermediates), `_bin/swb` (ELF, hex, A2L, map), `_log` (logs).
- Deliverables: ELF (about 120 MB with debug information), hex (about 40 MB), A2L (about 95 MB).

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
