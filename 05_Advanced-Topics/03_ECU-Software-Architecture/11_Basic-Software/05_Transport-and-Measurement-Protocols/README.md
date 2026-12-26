# Transport and Measurement Protocols

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Transport layers and the measurement protocol: CAN transport layer, FlexRay transport layer, XCP and the diagnostic adaptation.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_CANTransportLayer.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_FlexRayARTransportLayer.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_XCP.pdf` — Communication (R19-11)

## Key Concepts
- CAN transport layer
- FlexRay transport layer
- XCP module
- Diagnostic adaptation

## Map
```mermaid
flowchart LR
  T["Tester"] --> C["01 · CAN transport layer<br/>joins CAN frames"]
  T --> F["02 · FlexRay transport layer<br/>joins FlexRay frames"]
  C <-->|"requests, gateway"| R["PduR<br/>stores and forwards"]
  F <-->|"requests, gateway"| R
  R --> D["Dcm"]
  D --> A["04 · Diagnostic adaptation<br/>calls older services"]
  M["Measurement tool"] --> X["03 · XCP module<br/>own PDUs, no transport layer"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ext fill:#e0e0e0,color:#222222
  class C,F,R,D,A,X svc
  class T,M ext
```
*Diagnostic messages share the transport layers and PduR. XCP goes its own way to the bus interface.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [CAN transport layer](01_learning/01_can_transport_layer.md) · [practice](04_practice/01_can_transport_layer.toml) | `01_learning/01_can_transport_layer.md` | reviewed |
| 02 | [FlexRay transport layer](01_learning/02_flexray_transport_layer.md) · [practice](04_practice/02_flexray_transport_layer.toml) | `01_learning/02_flexray_transport_layer.md` | reviewed |
| 03 | [XCP module](01_learning/03_xcp_module.md) · [practice](04_practice/03_xcp_module.toml) | `01_learning/03_xcp_module.md` | reviewed |
| 04 | [Diagnostic adaptation](01_learning/04_diagnostic_adaptation.md) · [practice](04_practice/04_diagnostic_adaptation.toml) | `01_learning/04_diagnostic_adaptation.md` | reviewed |

## In the Reference Package
- `NeoComPtc`: CanTp, FrArTp, Xcp and diagnostic adaptation.
- The connections, times and lengths in the notes belong to one small invented ECU, the same as in the topic [CAN Stack](../03_CAN-Stack/README.md).
- Package pages: [NeoComPtc](../../18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
