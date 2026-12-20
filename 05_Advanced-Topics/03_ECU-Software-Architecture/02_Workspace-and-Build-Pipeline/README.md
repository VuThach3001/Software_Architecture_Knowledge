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
- Critical path and parallel actions; real timings from start times, not summed durations

## Map
```mermaid
flowchart LR
    N01["From sources to a flashable image"] --> N03["Two phase build"]
    N01 --> N04["Build stages in order"]
    N02["Workspace folders"] --> N03
    N03 --> N04
    N04 --> N05["Build logs and failure triage"]
    N02 --> N05
    N06["Component list and versions"] --> N07["Project tool pinning"]
    N07 --> N05
    N06 --> N02
```
*Start with note 01; 02–05 follow the build from its folders to its logs, 06–07 cover what is built and with which tools.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [From sources to a flashable image](01_learning/01_from_sources_to_a_flashable_image.md) · [practice](04_practice/01_from_sources_to_a_flashable_image.toml) | `01_learning/01_from_sources_to_a_flashable_image.md` | reviewed |
| 02 | [Workspace folders](01_learning/02_workspace_folders.md) · [practice](04_practice/02_workspace_folders.toml) | `01_learning/02_workspace_folders.md` | reviewed |
| 03 | [Two phase build](01_learning/03_two_phase_build.md) · [practice](04_practice/03_two_phase_build.toml) | `01_learning/03_two_phase_build.md` | reviewed |
| 04 | [Build stages in order](01_learning/04_build_stages_in_order.md) · [practice](04_practice/04_build_stages_in_order.toml) | `01_learning/04_build_stages_in_order.md` | reviewed |
| 05 | [Build logs and failure triage](01_learning/05_build_logs_and_failure_triage.md) · [practice](04_practice/05_build_logs_and_failure_triage.toml) | `01_learning/05_build_logs_and_failure_triage.md` | reviewed |
| 06 | [Component list and versions](01_learning/06_component_list_and_versions.md) · [practice](04_practice/06_component_list_and_versions.toml) | `01_learning/06_component_list_and_versions.md` | reviewed |
| 07 | [Project tool pinning](01_learning/07_project_tool_pinning.md) · [practice](04_practice/07_project_tool_pinning.toml) | `01_learning/07_project_tool_pinning.md` | reviewed |

## In the Reference Package
- Root files: tool pinning (a tools `.ini` file and `proj_properties.txt`), component list (`ProjectComponents.json`), build log (`build.log`, about 570,000 lines).
- Folders: `.buildframework` (action logs), `_neoout` (configuration output), `_neofwd` (forwarded values), `_neogen/neobuild` (build intermediates), `_bin/neobuild` (ELF, hex, A2L, map), `_neolog` (logs).
- Deliverables: ELF (about 120 MB with debug information), hex (about 40 MB), A2L (about 95 MB).
- Phase 1 (configuration process): about 750 actions in seven phases, 49 min; phase 2 (software build): 47 actions in twelve non-overlapping clusters (16 with the nested ones), 57 min of wall clock (77 min of summed action time — four data actions run in parallel).
- Output sizes after one full build: `_neogen` 4.4 GB (about 30,600 files), `_neolog` 1.5 GB, `_neoout` 1.4 GB, `_bin` 1.4 GB.
- Timings: `_neolog/neobuild/performanceLog.txt`; build graph: `_neolog/neofw/buildgraph_neobam.gml` (58 nodes, 341 edges); used tool versions: `_neolog/neobuild/tool_vers.log`.
- Component list: 141 components, 28,665 versioned entries; tool set: about 70 tools per build, four project pins that deviate from the build tool's baseline.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
