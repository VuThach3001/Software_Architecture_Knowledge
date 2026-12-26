# Communication Stack

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Communication Stack cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoCanStack — CAN controller driver, interface, state manager, network management and transceiver.
- NeoComCo — Collects the reasons that need a bus and turns them into communication requests; network-management application adapters.
- NeoComDia — Diagnostic communication manager with UDS and OBD service handlers.
- NeoComEOL — End-of-line and workshop test sequences, started by diagnostic routines.
- NeoComPtc — Transport layers for CAN and FlexRay, the measurement protocol XCP, and the adapter between Dcm and the OBD services.
- NeoComServices — Com, PDU router, IPDU multiplexer, large data Com, network-management interface and communication manager.
- NeoComVeh — Vehicle-specific communication layers and the network database with the generators that derive the configuration of the stack.
- NeoFrStack — FlexRay driver, interface, state manager, network management and transceiver.
- NeoLinStack — LIN driver, interface with the LIN transport layer, state manager and transceiver.
- NeoSentStack — SENT sensor protocol driver and interface.

## Map
```mermaid
flowchart TB
  VEH["NeoComVeh<br/>vehicle layer, database"]
  CO["NeoComCo<br/>demand for the bus"]
  DIA["NeoComDia<br/>Dcm"]
  EOL["NeoComEOL<br/>test sequences"]
  SRV["NeoComServices<br/>Com, PduR, ComM, Nm"]
  PTC["NeoComPtc<br/>CanTp, FrArTp, Xcp"]
  CAN["NeoCanStack"]
  FR["NeoFrStack"]
  LIN["NeoLinStack<br/>with LinTp"]
  SENT["NeoSentStack<br/>sensors, no network"]
  VEH --- SRV
  CO --> SRV
  EOL --- DIA --- SRV
  SRV --- PTC
  SRV --- CAN
  SRV --- FR
  SRV --- LIN
  PTC --- CAN
  PTC --- FR
  classDef srv fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef app fill:#cfe8ff,color:#152f43
  classDef bus fill:#d9f2d9,color:#193c2c
  class SRV,PTC,DIA srv
  class VEH,CO,SENT cdd
  class EOL app
  class CAN,FR,LIN bus
```
*Signals and diagnostic messages of every network pass through PduR in `NeoComServices`. XCP is the exception: it connects `NeoComPtc` directly with the bus packages. `NeoSentStack` has no line, because it takes no part in the networks.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoCanStack — the CAN bus modules, from the controller to network management](01_learning/01_NeoCanStack.md) · [practice](04_practice/01_NeoCanStack.toml) | `01_learning/01_NeoCanStack.md` | reviewed |
| 02 | [NeoComCo — who needs the bus, and why](01_learning/02_NeoComCo.md) · [practice](04_practice/02_NeoComCo.toml) | `01_learning/02_NeoComCo.md` | reviewed |
| 03 | [NeoComDia — the diagnostic communication manager](01_learning/03_NeoComDia.md) · [practice](04_practice/03_NeoComDia.toml) | `01_learning/03_NeoComDia.md` | reviewed |
| 04 | [NeoComEOL — end-of-line and workshop test sequences](01_learning/04_NeoComEOL.md) · [practice](04_practice/04_NeoComEOL.toml) | `01_learning/04_NeoComEOL.md` | reviewed |
| 05 | [NeoComPtc — transport layers, XCP and the diagnostic adapter](01_learning/05_NeoComPtc.md) · [practice](04_practice/05_NeoComPtc.toml) | `01_learning/05_NeoComPtc.md` | reviewed |
| 06 | [NeoComServices — Com, PduR and the bus-independent services](01_learning/06_NeoComServices.md) · [practice](04_practice/06_NeoComServices.toml) | `01_learning/06_NeoComServices.md` | reviewed |
| 07 | [NeoComVeh — the vehicle layer and the network database](01_learning/07_NeoComVeh.md) · [practice](04_practice/07_NeoComVeh.toml) | `01_learning/07_NeoComVeh.md` | reviewed |
| 08 | [NeoFrStack — the FlexRay bus modules](01_learning/08_NeoFrStack.md) · [practice](04_practice/08_NeoFrStack.toml) | `01_learning/08_NeoFrStack.md` | reviewed |
| 09 | [NeoLinStack — the LIN bus modules with their transport layer](01_learning/09_NeoLinStack.md) · [practice](04_practice/09_NeoLinStack.toml) | `01_learning/09_NeoLinStack.md` | reviewed |
| 10 | [NeoSentStack — receiving digital sensors with SENT](01_learning/10_NeoSentStack.md) · [practice](04_practice/10_NeoSentStack.toml) | `01_learning/10_NeoSentStack.md` | reviewed |

### Which package do I open?
The names are close to each other. This table separates them.

| Package | Holds | Open it for | Not here, but in | Project values |
|---|---|---|---|---|
| `NeoCanStack` | CAN driver, `CanIf`, `CanSM`, `CanNm`, `CanTrcv` | One CAN frame, bus-off, transceiver | `CanTp`: `NeoComPtc` | `NeoConf/NeoCanStack` and network data |
| `NeoFrStack` | FlexRay driver, `FrIf`, `FrSM`, `FrNm`, `FrTrcv` | Job list, slots, cluster state | `FrArTp`: `NeoComPtc` | Network data; transceiver in `NeoConf/NeoFrStack` |
| `NeoLinStack` | LIN driver, `LinIf` **with LinTp**, `LinSM`, `LinTrcv` | Schedule tables, LIN transport | Network management: none for LIN | `NeoConf/NeoLinStack` and network data |
| `NeoSentStack` | SENT driver and interface | One digital sensor | Networks: SENT has none | `NeoConf/NeoSentStack` |
| `NeoComServices` | **Com, PduR**, IpduM, LdCom, ComM, Nm | Signals in a PDU, routes, state of a network | Signals of the vehicle: `NeoComVeh` | Network data; transport routes in `NeoComPtc`; extra routes in `NeoConf/NeoComServices` |
| `NeoComPtc` | **Transport layers** `CanTp`, `FrArTp`; `Xcp`; adapter Dcm to OBD | Long messages, measurement tool | LinTp: `NeoLinStack`; Dcm: `NeoComDia`; OBD services behind the adapter: `NeoDiaBas` | `__NeoComPtc` and `NeoConf/NeoComPtc` |
| `NeoComVeh` | **Vehicle layer**, network database, generators | Physical value of a signal, change of the network matrix | Com itself: `NeoComServices` | `NeoComScl_NetMtrx` in the package: this *is* the network data |
| `NeoComCo` | Demand for communication, wake-up reasons, content of the network-management message | "Why is the bus awake?" | ComM and Nm: `NeoComServices`; timing with the bus: `NeoComVeh` | Network data |
| `NeoComDia` | **Dcm**: sessions, UDS services, callouts, OBD services as a part of Dcm | Diagnostic requests and responses | OBD services outside Dcm: `NeoDiaBas`; fault codes: `NeoDSMBas`; product data: `NeoDiaApl` | `__NeoComDia`, `NeoDiaApl`, `NeoConf/NeoComDia` |
| `NeoComEOL` | **End-of-line test sequences** | What happens after a test was started | The start request: `NeoComDia` and `NeoDiaApl` | `NeoConf/NeoComDia` |

"Network data" means the folder `NeoComVeh/NeoComScl_NetMtrx`.

The same information from the other side:

| I look for | Open |
|---|---|
| Com, PduR, IpduM, LdCom | `NeoComServices` |
| ComM, Nm | `NeoComServices`; the reasons for a request are in `NeoComCo` |
| `CanNm`, `FrNm` | `NeoCanStack`, `NeoFrStack` |
| Transport layer for CAN or FlexRay | `NeoComPtc`, folders `CanTp` and `FrArTp` |
| Transport layer for LIN | `NeoLinStack`, folder `LinIf`, files `LinIf_Tp_*` |
| XCP | `NeoComPtc`, folders `Xcp` and `NeoXcpAppl` |
| Network database | `NeoComVeh`, folder `NeoComScl_NetMtrx` |
| UDS services | `NeoComDia`, folders `DcmDspUDS_*` |
| OBD services | Two possible places: `NeoComDia`, folders `DcmDspOBD_*`, or `NeoDiaBas` behind `neo_DiagAdapt` in `NeoComPtc`. See [Diagnostic Communication](../../11_Basic-Software/08_Diagnostic-Communication/README.md) |
| End-of-line tests | `NeoComEOL`; the list of tests is in `NeoConf/NeoComDia` |

Protected communication is in none of the ten packages: SecOC is in `NeoSecServices`, end-to-end protection in `NeoE2EServices`.

## In the Reference Package
- Layer: services.
- `NeoCanStack`: 5 module folders; 19 arxml, 71 c, 18 h, 15 java, 48 tpl.
- `NeoComCo`: 5 module folders; 5 arxml, 3 c, 7 h, 16 tpl, 9 xml.
- `NeoComDia`: 42 module folders; 13 arxml, 219 c, 146 h, 6 java, 52 tpl, 24 xml.
- `NeoComEOL`: 70 module folders; 72 c, 199 h, 96 xml.
- `NeoComPtc`: 8 module folders; 18 arxml, 82 c, 43 h, 30 tpl, 7 xml.
- `NeoComServices`: 8 module folders; 19 arxml, 168 c, 29 h, 23 java, 123 tpl, 1 xml.
- `NeoComVeh`: 19 module folders; 60 arxml, 15 c, 46 h, 6 java, 212 tpl, 33 xml.
- `NeoFrStack`: 5 module folders; 12 arxml, 32 c, 14 h, 38 java, 46 tpl.
- `NeoLinStack`: 5 module folders; 11 arxml, 44 c, 17 h, 15 java, 47 tpl.
- `NeoSentStack`: 4 module folders; 10 arxml, 40 c, 10 h, 14 tpl.
- Package pages: [NeoCanStack](01_learning/01_NeoCanStack.md), [NeoComCo](01_learning/02_NeoComCo.md), [NeoComDia](01_learning/03_NeoComDia.md), [NeoComEOL](01_learning/04_NeoComEOL.md), [NeoComPtc](01_learning/05_NeoComPtc.md), [NeoComServices](01_learning/06_NeoComServices.md), [NeoComVeh](01_learning/07_NeoComVeh.md), [NeoFrStack](01_learning/08_NeoFrStack.md), [NeoLinStack](01_learning/09_NeoLinStack.md), [NeoSentStack](01_learning/10_NeoSentStack.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
