# Mode Management

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Mode-management packages: the BSW mode manager with its rules and reports, the communication-manager channels, and the "partition manager", which is really a queue between separated software parts.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_BSWModeManager.pdf` — ModeManagement (R19-11)
  - `AUTOSAR_SWS_COMManager.pdf` — SystemServices (R19-11)
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11), chapter 7.10 (IOC)

## Key Concepts
- Mode rules and action lists
- Rule reports and graphs
- ComM channels and users
- Partition manager: a queue across protection borders

## Map

```mermaid
flowchart LR
  F["Software functions"] -->|"demand"| N03["03 Communication manager channels"]
  N03 -->|"request mode"| SM["Bus state managers"]
  SM -->|"report state"| N01["01 Mode manager package"]
  N01 -->|"evaluates"| N02["02 Mode rules and reports"]
  N02 -->|"switch"| PG["PDU groups, NM"]
  N04["04 Partition manager"] -->|"carries results"| SC["Safety checks across tasks and cores"]
  classDef app fill:#cfe8ff
  classDef svc fill:#e6d9ff
  classDef ecu fill:#d9f2d9
  class F,SC app
  class N01,N02,N03,N04,PG svc
  class SM ecu
```
*Notes 01 to 03 form one chain, from a demand for communication to switched PDU groups. Note 04 stands alone: it carries data, not modes.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Mode manager package](01_learning/01_mode_manager_package.md) · [practice](04_practice/01_mode_manager_package.toml) | `01_learning/01_mode_manager_package.md` | reviewed |
| 02 | [Mode rules and reports](01_learning/02_mode_rules_and_reports.md) · [practice](04_practice/02_mode_rules_and_reports.toml) | `01_learning/02_mode_rules_and_reports.md` | reviewed |
| 03 | [Communication manager channels](01_learning/03_communication_manager_channels.md) · [practice](04_practice/03_communication_manager_channels.toml) | `01_learning/03_communication_manager_channels.md` | reviewed |
| 04 | [Partition manager](01_learning/04_partition_manager.md) · [practice](04_practice/04_partition_manager.toml) | `01_learning/04_partition_manager.md` | reviewed |

## In the Reference Package
- `NeoBSMM/BswM` is a generic rule engine. Its rules and ports come from the packages that own the buses (`NeoComVeh`) and the diagnostics (`NeoComDia`).
- The rule report in `_neoout` has one graph per rule, one per port and one overview.
- `NeoComServices/ComM` runs one channel per bus. A project layer turns the demands of the software functions into requests of the ComM users.
- The buses, rules and times in notes 01 to 03 belong to one small invented ECU with two CAN buses.
- `NeoPartnMgr` contains one queue component. Its user is `NeoSftyHw`.
- Package pages: [NeoBSMM](../../18_Package-Atlas/15_System-Services/), [NeoComServices](../../18_Package-Atlas/11_Communication-Stack/), [NeoPartnMgr](../../18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
