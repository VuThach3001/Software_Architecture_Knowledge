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

## Map
```mermaid
flowchart TB
  A["01 · Package tour<br/>one received frame"] --> B["02 · CAN driver<br/>filters, FIFO, interrupt"]
  B --> C["03 · CAN interface<br/>ids, buffers, PDU modes"]
  C --> D["04 · State manager<br/>one bus-off, step by step"]
  C --> E["05 · Network management<br/>awake and asleep together"]
  D --> F["06 · Transceiver<br/>modes through another driver"]
  A --> G["07 · Generators<br/>from seconds to ticks"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class D,E srv
  class C,F ecu
  class B mcal
```
*Read 01 to 04 in order: they follow one frame up and one bus-off back to normal.*

## Notes
Each note has seven practice items in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [CAN package tour](01_learning/01_can_package_tour.md) · [practice](04_practice/01_can_package_tour.toml) | `01_learning/01_can_package_tour.md` | reviewed |
| 02 | [CAN driver](01_learning/02_can_driver.md) · [practice](04_practice/02_can_driver.toml) | `01_learning/02_can_driver.md` | reviewed |
| 03 | [CAN interface](01_learning/03_can_interface.md) · [practice](04_practice/03_can_interface.toml) | `01_learning/03_can_interface.md` | reviewed |
| 04 | [CAN state manager and bus off](01_learning/04_can_state_manager_and_bus_off.md) · [practice](04_practice/04_can_state_manager_and_bus_off.toml) | `01_learning/04_can_state_manager_and_bus_off.md` | reviewed |
| 05 | [CAN network management](01_learning/05_can_network_management.md) · [practice](04_practice/05_can_network_management.toml) | `01_learning/05_can_network_management.md` | reviewed |
| 06 | [CAN transceiver](01_learning/06_can_transceiver.md) · [practice](04_practice/06_can_transceiver.toml) | `01_learning/06_can_transceiver.md` | reviewed |
| 07 | [Configuration generators](01_learning/07_configuration_generators.md) · [practice](04_practice/07_configuration_generators.toml) | `01_learning/07_configuration_generators.md` | reviewed |

## In the Reference Package
- `NeoCanStack`: `neo_Can` (M_CAN controller driver, delivered as a template), CanIf, CanSM, CanNm, CanTrcv.
- Two generator technologies: Xpand templates (`*.xpt`) with workflows (`*.oaw`) for `neo_Can`, CanIf and CanSM. Java with FreeMarker templates (`*.ftl`) for CanNm and CanTrcv.
- The numbers in the notes (PDUs, times, bit timing, RAM) belong to one small invented ECU with two CAN buses.
- Package pages: [NeoCanStack](../../18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
