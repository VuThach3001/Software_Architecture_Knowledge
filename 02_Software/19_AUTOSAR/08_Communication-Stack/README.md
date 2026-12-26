# Communication Stack

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The AUTOSAR communication stack from signals to frames: Com, PduR, interfaces, drivers, state managers, network management and transport layers.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ AUTOSAR Basics | AUTOSAR Tutorial | Architecture | Automotive](https://www.youtube.com/watch?v=7b5BY1IAfwY)
  - [🎞️ Introduction to AUTOSAR](https://www.youtube.com/watch?v=NfZI8wvgZPo)
  - [🎞️ Udemy - Autosar Architecture (Learn from Scratch with Demo)](https://www.udemy.com/course/autosar-architecture/)
- 📝 Articles:
  - [📝 OSEK OS Overview](https://www.autosartoday.com/posts/osek_os_overview)
- 🔗 Links:
  - [🔗 AUTOSAR Standards](https://www.autosar.org/standards)
  - [💎 🔗 OSEK/VDX Operating System Specification 2.2.3](https://www.osek-vdx.org/mirror/os223.pdf)
  - [💎 🔗 OSEK/VDX OIL (OSEK Implementation Language) Specification 2.4.1](https://www.osek-vdx.org/mirror/oil241.pdf)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_COM.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_PDURouter.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANInterface.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANDriver.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANStateManager.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANNetworkManagement.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANTransportLayer.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_IPDUMultiplexer.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_LINInterface.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_FlexRayInterface.pdf` — Communication (R19-11)
  - `AUTOSAR_TPS_SystemTemplate.pdf` and `AUTOSAR_SWS_CommunicationStackTypes.pdf` — PDU layouts and types (R19-11)
  - `AUTOSAR_SWS_CANTransceiverDriver.pdf` — physical interface modes (R19-11)
  - `AUTOSAR_SWS_COMManager.pdf` and `AUTOSAR_SWS_NetworkManagementInterface.pdf` — network requests (R19-11)
  - `AUTOSAR_SWS_LargeDataCOM.pdf` — large and variable-length data (R19-11)
  - `AUTOSAR_SWS_LINDriver.pdf` and `AUTOSAR_SWS_LINStateManager.pdf` — LIN operation (R19-11)
  - `AUTOSAR_SWS_FlexRayDriver.pdf`, `AUTOSAR_SWS_FlexRayStateManager.pdf` and `AUTOSAR_SWS_FlexRayNetworkManagement.pdf` — FlexRay operation (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- PDUs and the stack overview
- Com
- PDU router
- CAN interface
- CAN driver and transceiver
- CAN state manager
- Network management
- CAN transport layer
- IPDU multiplexer and large data
- LIN stack
- FlexRay stack

## Map
```mermaid
flowchart TB
  A["01 · PDU concept and stack overview"] --> B["02 · Com"]
  B --> C["03 · PDU Router"]
  C --> D["04 · CAN interface"]
  D --> E["05 · CAN driver and transceiver"]
  E --> F["06 · CAN state manager"]
  F --> G["07 · Network management"]
  C --> H["08 · CAN transport layer"]
  H --> I["09 · I-PDU multiplexer<br/>and Large Data COM"]
  C --> J["10 · LIN stack"]
  C --> K["11 · FlexRay stack"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class B,C,F,G,H,I svc
  class D ecu
  class E mcal
```
*The arrows suggest a reading order. Follow the CAN branch to trace a wheel speed, then compare transport, LIN schedules and FlexRay slots.*

## Notes
Each draft has three exercises and three flashcards in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [PDU concept and stack overview](01_learning/01_pdu_concept_and_stack_overview.md) · [practice](04_practice/01_pdu_concept_and_stack_overview.toml) | `01_learning/01_pdu_concept_and_stack_overview.md` | reviewed |
| 02 | [Com](01_learning/02_com.md) · [practice](04_practice/02_com.toml) | `01_learning/02_com.md` | reviewed |
| 03 | [PDU Router](01_learning/03_pdu_router.md) · [practice](04_practice/03_pdu_router.toml) | `01_learning/03_pdu_router.md` | draft |
| 04 | [CAN interface](01_learning/04_can_interface.md) · [practice](04_practice/04_can_interface.toml) | `01_learning/04_can_interface.md` | draft |
| 05 | [CAN driver and transceiver](01_learning/05_can_driver_and_transceiver.md) · [practice](04_practice/05_can_driver_and_transceiver.toml) | `01_learning/05_can_driver_and_transceiver.md` | reviewed |
| 06 | [CAN state manager](01_learning/06_can_state_manager.md) · [practice](04_practice/06_can_state_manager.toml) | `01_learning/06_can_state_manager.md` | reviewed |
| 07 | [Network management](01_learning/07_network_management.md) · [practice](04_practice/07_network_management.toml) | `01_learning/07_network_management.md` | reviewed |
| 08 | [CAN transport layer](01_learning/08_can_transport_layer.md) · [practice](04_practice/08_can_transport_layer.toml) | `01_learning/08_can_transport_layer.md` | reviewed |
| 09 | [I-PDU multiplexer and Large Data COM](01_learning/09_ipdu_multiplexer_and_large_data_com.md) · [practice](04_practice/09_ipdu_multiplexer_and_large_data_com.toml) | `01_learning/09_ipdu_multiplexer_and_large_data_com.md` | reviewed |
| 10 | [LIN stack](01_learning/10_lin_stack.md) · [practice](04_practice/10_lin_stack.toml) | `01_learning/10_lin_stack.md` | reviewed |
| 11 | [FlexRay stack](01_learning/11_flexray_stack.md) · [practice](04_practice/11_flexray_stack.toml) | `01_learning/11_flexray_stack.md` | reviewed |

## In the Reference Package
- Trace a transmit request from `NeoComServices` into `NeoCanStack` with the generated routing tables in `_neoout`. The [overview](01_learning/01_pdu_concept_and_stack_overview.md) shows which identifiers to follow.
- Compare transport in `NeoComPtc` with the scheduled communication in `NeoLinStack` and `NeoFrStack`. Vehicle communication inputs live in `NeoComVeh`.
- [Communication Stack package atlas](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/README.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
