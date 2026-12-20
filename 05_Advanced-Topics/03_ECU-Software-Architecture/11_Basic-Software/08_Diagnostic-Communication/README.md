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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Package tour | `01_learning/01_package_tour.md` | planned |
| 02 | Session and service dispatch | `01_learning/02_session_and_service_dispatch.md` | planned |
| 03 | UDS services | `01_learning/03_uds_services.md` | planned |
| 04 | OBD modes | `01_learning/04_obd_modes.md` | planned |
| 05 | Diagnostic application layer | `01_learning/05_diagnostic_application_layer.md` | planned |
| 06 | End of line services | `01_learning/06_end_of_line_services.md` | planned |
| 07 | Diagnostic data description | `01_learning/07_diagnostic_data_description.md` | planned |

## In the Reference Package
- `NeoComDia` (Dcm core, dispatch, UDS handlers `DcmDspUDS_*`, OBD handlers `DcmDspOBD_Mode*`), `NeoComEOL` (end-of-line and service routines).
- Package pages: [NeoComDia](../../18_Package-Atlas/11_Communication-Stack/), [NeoComEOL](../../18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
