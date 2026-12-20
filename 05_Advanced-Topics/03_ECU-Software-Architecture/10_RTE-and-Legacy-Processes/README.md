# RTE and Legacy Processes

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
How components talk: the RTE package, the top-level composition, the ECU extract, generated RTE files and plugins, and the legacy process concept with message-based data exchange wrapped as runnables.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_RTE.pdf` — RTE (R19-11)
  - `AUTOSAR_EXP_VFB.pdf` — General (R19-11)
  - `AUTOSAR_TPS_SoftwareComponentTemplate.pdf` — MethodologyAndTemplates (R19-11)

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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | RTE package tour | `01_learning/01_rte_package_tour.md` | planned |
| 02 | Top level composition and flat view | `01_learning/02_top_level_composition_and_flat_view.md` | planned |
| 03 | ECU extract and flat map | `01_learning/03_ecu_extract_and_flat_map.md` | planned |
| 04 | Generated RTE files | `01_learning/04_generated_rte_files.md` | planned |
| 05 | RTE plugins in use | `01_learning/05_rte_plugins_in_use.md` | planned |
| 06 | Process concept | `01_learning/06_process_concept.md` | planned |
| 07 | Message based data exchange | `01_learning/07_message_based_data_exchange.md` | planned |
| 08 | Export import declarations | `01_learning/08_export_import_declarations.md` | planned |
| 09 | Processes wrapped as runnables | `01_learning/09_processes_wrapped_as_runnables.md` | planned |
| 10 | Native component vs legacy process | `01_learning/10_native_component_vs_legacy_process.md` | planned |
| 11 | Cross core communication | `01_learning/11_cross_core_communication.md` | planned |
| 12 | BSW scheduler headers | `01_learning/12_bsw_scheduler_headers.md` | planned |

## In the Reference Package
- `NeoConf/__CONFIG`: top-level composition (about 63 component prototypes, 200 connectors), ECU flat view (about 91 prototypes, 290 connectors), ECU and system extracts.
- About 1,080 wrapper component types are generated (`_neoout/neo_OsArSchedExtn_Component_SWCD.arxml`): each process `X_Proc` becomes runnable `RE_X_Proc` with a timing event on its task.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
