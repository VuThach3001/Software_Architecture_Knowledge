# CAN

> 🟧 Recommended · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
CAN and CAN FD: frames, arbitration and errors, bus-off and recovery, network management and the ISO 15765 transport protocol.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️👶 Microchip University - CAN and CAN FD Protocol and Physical Layer Basics](https://mu.microchip.com/understanding-the-can-fd-protocol)
  - [🎞️👶 CAN Bus: Serial Communication - How It Works?](https://www.youtube.com/watch?v=JZSCzRT9TTo&t=21s)
  - [🎞️👶 CAN Bus: A Beginners Guide Part 1](https://www.youtube.com/watch?v=YBrU_eZM110)
  - [🎞️👶 CAN Bus: A Beginners Guide Part 2](https://www.youtube.com/watch?v=z5CVljiLhvc)
  - [🎞️💎 Microchip University - Designing and Implementing a CAN FD Network](https://mu.microchip.com/designing-and-implementing-a-can-fd-network)
  - [🎞️ Improving my electric longboard with a CAN Bus! What can the CAN Bus do? EB#44](https://www.youtube.com/watch?v=PL0TPdrhMuI)
  - [🎞️ CAN Bus, OBD2 & J1939 Explained (YouTube Playlist)](https://www.youtube.com/playlist?list=PLpV68vjf4Xo4vZ_SjJ6tTlomYm-k18vDZ)
- 📝 Articles:
  - [📝👶 CAN bus in 2024: Operation, Advantages and Recent Developments](https://www.parlezvoustech.com/en/bus-can-2024-technologie-avantages-evolutions/)
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_CANDriver.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANInterface.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANStateManager.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANNetworkManagement.pdf` — Communication (R19-11)
  - `AUTOSAR_SWS_CANTransportLayer.pdf` — Communication (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Dominant and recessive level, the data frame, bit stuffing
- Bitwise arbitration, acknowledge and the five error types
- CAN FD: two bit rates, up to 64 bytes, stronger checksum
- Error counters, error passive, bus-off and recovery
- Network management: how all nodes sleep and wake together
- ISO 15765-2 transport protocol: long messages in small frames

## Map
```mermaid
flowchart TB
  A["01 · Frame, arbitration, errors<br/>How does one frame cross the bus?"] --> B["02 · CAN FD<br/>How do more bytes fit in?"]
  A --> C["03 · Bus-off and recovery<br/>What if a node fails again and again?"]
  A --> D["04 · Network management<br/>When may the whole bus sleep?"]
  A --> E["05 · Transport protocol<br/>How do long messages travel?"]
  B --> E
  classDef wire fill:#cfe8ff,color:#17324d
  classDef node fill:#ffe4b3,color:#4a3300
  classDef msg fill:#d9f2d9,color:#193c2c
  class A,B wire
  class C,D node
  class E msg
```
*Start with note 01. The other notes need its frame, its error flag and its bit counts.*

## Notes
Each note has eight practice items in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [CAN frame, arbitration and errors](01_learning/01_frame_arbitration_errors.md) · [practice](04_practice/01_frame_arbitration_errors.toml) | `01_learning/01_frame_arbitration_errors.md` | reviewed |
| 02 | [CAN FD](01_learning/02_can_fd.md) · [practice](04_practice/02_can_fd.toml) | `01_learning/02_can_fd.md` | reviewed |
| 03 | [Bus-off and recovery](01_learning/03_bus_off_and_recovery.md) · [practice](04_practice/03_bus_off_and_recovery.toml) | `01_learning/03_bus_off_and_recovery.md` | reviewed |
| 04 | [Network management basics](01_learning/04_network_management_basics.md) · [practice](04_practice/04_network_management_basics.toml) | `01_learning/04_network_management_basics.md` | reviewed |
| 05 | [Transport protocol ISO 15765-2](01_learning/05_transport_protocol_iso_15765.md) · [practice](04_practice/05_transport_protocol_iso_15765.toml) | `01_learning/05_transport_protocol_iso_15765.md` | reviewed |

## In the Reference Package
- `NeoCanStack` (`neo_Can` for the M_CAN controller, CanIf, CanSM, CanNm, CanTrcv), `NeoComPtc` (CanTp), `NeoComServices` (Com, PduR, Nm).
- Package pages: [NeoCanStack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoComPtc](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoComServices](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
