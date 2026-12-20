# Com Services

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Signal-level communication: Com, PduR, the network-management interface, IPDU multiplexer and large data, network matrix to configuration, vehicle communication layers and the communication coordinator.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_COM.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_PDURouter.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_NetworkManagementInterface.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_IPDUMultiplexer.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_LargeDataCOM.pdf` — Communication (R19-11)

## Key Concepts
- Com signals, groups and PDUs
- PDU router paths
- Network-management interface
- IPDU multiplexer and large data
- Network matrix to configuration
- Vehicle communication layers
- Communication coordinator

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Com services package tour | `01_learning/01_com_services_package_tour.md` | planned |
| 02 | Com | `01_learning/02_com.md` | planned |
| 03 | PDU router | `01_learning/03_pdu_router.md` | planned |
| 04 | Network management interface | `01_learning/04_network_management_interface.md` | planned |
| 05 | IPDU multiplexer and large data com | `01_learning/05_ipdu_multiplexer_and_large_data_com.md` | planned |
| 06 | Network matrix to configuration | `01_learning/06_network_matrix_to_configuration.md` | planned |
| 07 | Vehicle communication layers | `01_learning/07_vehicle_communication_layers.md` | planned |
| 08 | Communication coordinator | `01_learning/08_communication_coordinator.md` | planned |

## In the Reference Package
- `NeoComServices` (Com, ComM, PduR, Nm, LdCom, IpduM), `NeoComVeh` (interface layer, signal layer, network matrix), `NeoComCo` (network-management application adapters).
- Package pages: [NeoComServices](../../18_Package-Atlas/11_Communication-Stack/), [NeoComVeh](../../18_Package-Atlas/11_Communication-Stack/), [NeoComCo](../../18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
