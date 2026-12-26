# RTE and Legacy Processes

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Learn how to trace a component from the ECU model to a generated task, then follow a value from a writer to a reader. The monitor in notes 06–10 shows why scheduling a legacy process as a runnable can leave its existing message interface in place.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_RTE.pdf` — RTE generation, runnable dispatch, implementation plugins and the BSW scheduler (R19-11)
  - `AUTOSAR_EXP_VFB.pdf` — Virtual Functional Bus and communication between software components (R19-11)
  - `AUTOSAR_TPS_SoftwareComponentTemplate.pdf` — Component types, ports, connectors, runnables and events (R19-11)
  - `AUTOSAR_TPS_SystemTemplate.pdf` — ECU extracts, deployment mappings and flat instance descriptors (R19-11)
  - `AUTOSAR_SWS_OS.pdf` — OS application placement and IOC sender and receiver APIs (R19-11)
  - `AUTOSAR_SWS_BSWGeneral.pdf` — BSW module headers and scheduler interface includes (R19-11)

## Key Concepts
- Top-level composition and flat view
- ECU extract and flat map
- Generated RTE files
- RTE implementation plugins
- Process concept
- Messages through export/import declarations
- Processes wrapped as runnables
- Native component versus legacy process
- Cross-core communication
- BSW scheduler headers

## Map
```mermaid
flowchart TB
  N01["01 · RTE package tour"]
  N02["02 · Top-level composition and flat view"]
  N03["03 · ECU extract and flat map"]
  N04["04 · Generated RTE files"]
  N05["05 · RTE plugins in use"]
  N06["06 · Process concept"]
  N07["07 · Message-based data exchange"]
  N08["08 · Export and import declarations"]
  N09["09 · Processes wrapped as runnables"]
  N10["10 · Native component vs legacy process"]
  N11["11 · Cross-core communication"]
  N12["12 · BSW scheduler headers"]
  N01 --> N02 --> N03 --> N04
  N01 --> N06 --> N07 --> N08
  N06 --> N09
  N04 --> N05
  N04 --> N09
  N09 --> N10
  N08 --> N10
  N04 --> N11
  N04 --> N12
```
*Follow the model through notes 01–05 or start with a process in note 06. The two paths meet in the generated task in note 09.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same stem).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [RTE package tour](01_learning/01_rte_package_tour.md) · [practice](04_practice/01_rte_package_tour.toml) | `01_learning/01_rte_package_tour.md` | reviewed |
| 02 | [Top-level composition and flat view](01_learning/02_top_level_composition_and_flat_view.md) · [practice](04_practice/02_top_level_composition_and_flat_view.toml) | `01_learning/02_top_level_composition_and_flat_view.md` | reviewed |
| 03 | [ECU extract and flat map](01_learning/03_ecu_extract_and_flat_map.md) · [practice](04_practice/03_ecu_extract_and_flat_map.toml) | `01_learning/03_ecu_extract_and_flat_map.md` | reviewed |
| 04 | [Generated RTE files](01_learning/04_generated_rte_files.md) · [practice](04_practice/04_generated_rte_files.toml) | `01_learning/04_generated_rte_files.md` | reviewed |
| 05 | [RTE plugins in use](01_learning/05_rte_plugins_in_use.md) · [practice](04_practice/05_rte_plugins_in_use.toml) | `01_learning/05_rte_plugins_in_use.md` | reviewed |
| 06 | [Process concept](01_learning/06_process_concept.md) · [practice](04_practice/06_process_concept.toml) | `01_learning/06_process_concept.md` | reviewed |
| 07 | [Message-based data exchange](01_learning/07_message_based_data_exchange.md) · [practice](04_practice/07_message_based_data_exchange.toml) | `01_learning/07_message_based_data_exchange.md` | reviewed |
| 08 | [Export and import declarations](01_learning/08_export_import_declarations.md) · [practice](04_practice/08_export_import_declarations.toml) | `01_learning/08_export_import_declarations.md` | reviewed |
| 09 | [Processes wrapped as runnables](01_learning/09_processes_wrapped_as_runnables.md) · [practice](04_practice/09_processes_wrapped_as_runnables.toml) | `01_learning/09_processes_wrapped_as_runnables.md` | reviewed |
| 10 | [Native component vs legacy process](01_learning/10_native_component_vs_legacy_process.md) · [practice](04_practice/10_native_component_vs_legacy_process.toml) | `01_learning/10_native_component_vs_legacy_process.md` | reviewed |
| 11 | [Cross-core communication](01_learning/11_cross_core_communication.md) · [practice](04_practice/11_cross_core_communication.toml) | `01_learning/11_cross_core_communication.md` | reviewed |
| 12 | [BSW scheduler headers](01_learning/12_bsw_scheduler_headers.md) · [practice](04_practice/12_bsw_scheduler_headers.toml) | `01_learning/12_bsw_scheduler_headers.md` | reviewed |

## In the Reference Package
- `NeoConf/__CONFIG` holds the top-level composition, the ECU flat view, the ECU extract and the flat map. The RTE configuration step adds generated counterparts beside its input list.
- `_neoout/neo_OsArSchedExtn_Component_SWCD.arxml` describes the legacy processes as application component types with runnable entities. Timing, external trigger, initialization and background events can all occur in this file.
- For a plugin investigation, [resolve a connector](01_learning/02_top_level_composition_and_flat_view.md), [check the flat map](01_learning/03_ecu_extract_and_flat_map.md) and [follow the selection to a call](01_learning/05_rte_plugins_in_use.md).
- `iocNeeds.arxml` lists the communication objects that the RTE asks from the OS. [Note 11](01_learning/11_cross_core_communication.md) shows how to find the cores at both ends.
- Counts, positions, tasks and cores in the examples of these notes belong to small invented projects. The monitor `NeoDemo_Mon` is invented as well.

## Practice
Each practice link above leads to three exercises and three flashcards in `04_practice/`. See [the practice format](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
