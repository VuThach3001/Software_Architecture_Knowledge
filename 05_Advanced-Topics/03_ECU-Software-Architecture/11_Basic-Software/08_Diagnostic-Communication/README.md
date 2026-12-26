# Diagnostic Communication

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The diagnostic communication package: session and service dispatch, UDS and OBD services, the diagnostic application layer, end-of-line services and diagnostic data descriptions.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_DiagnosticCommunicationManager.pdf` — Diagnostics (R19-11)

## Key Concepts
- Package tour
- Session and service dispatch
- UDS services
- OBD services
- Diagnostic application layer
- End-of-line services
- Diagnostic data description

## Map
```mermaid
flowchart TB
  A["01 · Package tour<br/>Where is which code?"] --> B["02 · Dispatch<br/>From request to handler"]
  B --> C["03 · UDS services<br/>Read data, control a routine"]
  B --> D["04 · OBD modes<br/>Adapter and PID masks"]
  C --> E["05 · Application layer<br/>Numbers and variables"]
  D --> E
  C --> F["06 · End-of-line services<br/>Tests in a slower task"]
  E --> G["07 · Data description<br/>What the tester needs"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3c00
  class B,C svc
  class E,F app
  class D cdd
```
*Start with the package tour, then follow a request downwards. Note 07 looks at the same data from the side of the tester.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Each note has seven or eight practice items.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Package tour](01_learning/01_package_tour.md) · [practice](04_practice/01_package_tour.toml) | `01_learning/01_package_tour.md` | reviewed |
| 02 | [Session and service dispatch](01_learning/02_session_and_service_dispatch.md) · [practice](04_practice/02_session_and_service_dispatch.toml) | `01_learning/02_session_and_service_dispatch.md` | reviewed |
| 03 | [UDS services](01_learning/03_uds_services.md) · [practice](04_practice/03_uds_services.toml) | `01_learning/03_uds_services.md` | reviewed |
| 04 | [OBD modes](01_learning/04_obd_modes.md) · [practice](04_practice/04_obd_modes.toml) | `01_learning/04_obd_modes.md` | reviewed |
| 05 | [Diagnostic application layer](01_learning/05_diagnostic_application_layer.md) · [practice](04_practice/05_diagnostic_application_layer.toml) | `01_learning/05_diagnostic_application_layer.md` | reviewed |
| 06 | [End of line services](01_learning/06_end_of_line_services.md) · [practice](04_practice/06_end_of_line_services.toml) | `01_learning/06_end_of_line_services.md` | reviewed |
| 07 | [Diagnostic data description](01_learning/07_diagnostic_data_description.md) · [practice](04_practice/07_diagnostic_data_description.toml) | `01_learning/07_diagnostic_data_description.md` | reviewed |

## In the Reference Package
- `NeoComDia`: Dcm core, UDS services (`DcmDspUDS_*`), base configuration and generators. Its own OBD folders (`DcmDspOBD_*`) are an alternative to the OBD services in `NeoDiaBas`.
- `NeoDiaApl`: read functions and routines of the product. `NeoDiaBas` and `NeoDiaSrv`: OBD services and lists of signals.
- `NeoComEOL`: end-of-line and workshop tests. `NeoComPtc`: adapter between Dcm and the OBD services.
- Package pages: [NeoComDia, NeoComEOL](../../18_Package-Atlas/11_Communication-Stack/), [diagnostic packages](../../18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
