# CAN Stack

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The CAN package: controller driver, CAN interface, state manager and bus-off handling, network management, transceiver, and the generators that configure them.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_CANDriver.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANInterface.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANStateManager.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANNetworkManagement.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANTransceiverDriver.pdf` — Communication (R19-11)

## Key Concepts
- Controller driver
- CAN interface
- State manager and bus-off
- Network management
- Transceiver
- Configuration generators

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | CAN package tour | `01_learning/01_can_package_tour.md` | planned |
| 02 | CAN driver | `01_learning/02_can_driver.md` | planned |
| 03 | CAN interface | `01_learning/03_can_interface.md` | planned |
| 04 | CAN state manager and bus off | `01_learning/04_can_state_manager_and_bus_off.md` | planned |
| 05 | CAN network management | `01_learning/05_can_network_management.md` | planned |
| 06 | CAN transceiver | `01_learning/06_can_transceiver.md` | planned |
| 07 | Configuration generators | `01_learning/07_configuration_generators.md` | planned |

## In the Reference Package
- `NeoCanStack`: `neo_Can` (M_CAN controller driver), CanIf, CanSM, CanNm, CanTrcv; generators as Xpand templates (`*.xpt`) and workflows (`*.oaw`).
- Package pages: [NeoCanStack](../../18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
