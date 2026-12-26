# System Diagnosis

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
System diagnosis on the application side: system observer, diagnostic application, fault management application side.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- System observer
- Diagnostic application
- Fault management, application side

## Map
```mermaid
flowchart LR
  C["Component<br/>with a new check"] --> A["01 · System observer<br/>How close to the limit?"]
  C --> B["02 · Diagnostic application<br/>Which value can a tester read?"]
  C --> D["03 · Fault management<br/>What happens when it fails?"]
  A --> T["Tester in the workshop"]
  B --> T
  D --> T
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  classDef oth fill:#e0e0e0,stroke:#777777,color:#222222
  class C,A,B,D app
  class T oth
```
*All three notes follow the same invented heater component. Each one shows another way from the component to the tester.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). All notes are drafts:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [System observer](01_learning/01_system_observer.md) · [practice](04_practice/01_system_observer.toml) | `01_learning/01_system_observer.md` | reviewed |
| 02 | [Diagnostic application](01_learning/02_diagnostic_application.md) · [practice](04_practice/02_diagnostic_application.toml) | `01_learning/02_diagnostic_application.md` | reviewed |
| 03 | [Fault management application side](01_learning/03_fault_management_application_side.md) · [practice](04_practice/03_fault_management_application_side.toml) | `01_learning/03_fault_management_application_side.md` | reviewed |

## In the Reference Package
- `NeoSysCo`, `NeoDiaApl`, `NeoDSMApl`.
- Package pages: [NeoSysCo](../../18_Package-Atlas/05_Engine-and-Torque/), [NeoDiaApl](../../18_Package-Atlas/15_System-Services/), [NeoDSMApl](../../18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
