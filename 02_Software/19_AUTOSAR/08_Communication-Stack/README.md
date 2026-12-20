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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | PDU concept and stack overview | `01_learning/01_pdu_concept_and_stack_overview.md` | planned |
| 02 | Com | `01_learning/02_com.md` | planned |
| 03 | PDU router | `01_learning/03_pdu_router.md` | planned |
| 04 | CAN interface | `01_learning/04_can_interface.md` | planned |
| 05 | CAN driver and transceiver | `01_learning/05_can_driver_and_transceiver.md` | planned |
| 06 | CAN state manager | `01_learning/06_can_state_manager.md` | planned |
| 07 | Network management | `01_learning/07_network_management.md` | planned |
| 08 | CAN transport layer | `01_learning/08_can_transport_layer.md` | planned |
| 09 | IPDU multiplexer and large data com | `01_learning/09_ipdu_multiplexer_and_large_data_com.md` | planned |
| 10 | LIN stack | `01_learning/10_lin_stack.md` | planned |
| 11 | Flexray stack | `01_learning/11_flexray_stack.md` | planned |

## In the Reference Package
- `NeoComServices`, `NeoCanStack`, `NeoComPtc`, `NeoLinStack`, `NeoFrStack`, `NeoComVeh`.
- Package pages: [NeoComServices](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoCanStack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoComPtc](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoLinStack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoFrStack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
