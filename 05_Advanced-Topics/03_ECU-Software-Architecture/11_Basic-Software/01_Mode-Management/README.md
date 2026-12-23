# Mode Management

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Mode-management packages: the BSW mode manager with its rules and reports, communication-manager channels and the partition manager.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_BSWModeManager.pdf` — ModeManagement (R19-11)
  - `AUTOSAR_SWS_COMManager.pdf` — SystemServices (R19-11)

## Key Concepts
- Mode rules and action lists
- Rule reports and graphs
- ComM channels and users
- Partition manager

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Mode manager package | `01_learning/01_mode_manager_package.md` | planned |
| 02 | Mode rules and reports | `01_learning/02_mode_rules_and_reports.md` | planned |
| 03 | Communication manager channels | `01_learning/03_communication_manager_channels.md` | planned |
| 04 | Partition manager | `01_learning/04_partition_manager.md` | planned |

## In the Reference Package
- `NeoBSMM/BswM` (mode rules; the configuration output also holds graphs of the rules), `NeoComServices/ComM`, `NeoPartnMgr`.
- Package pages: [NeoBSMM](../../18_Package-Atlas/15_System-Services/), [NeoComServices](../../18_Package-Atlas/11_Communication-Stack/), [NeoPartnMgr](../../18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
