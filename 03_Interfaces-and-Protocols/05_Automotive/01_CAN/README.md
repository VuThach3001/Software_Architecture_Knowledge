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
- Frames, identifiers and arbitration
- CAN FD
- Error counters and bus-off
- Network management
- ISO 15765-2 transport protocol

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Frame arbitration errors | `01_learning/01_frame_arbitration_errors.md` | planned |
| 02 | CAN FD | `01_learning/02_can_fd.md` | planned |
| 03 | Bus off and recovery | `01_learning/03_bus_off_and_recovery.md` | planned |
| 04 | Network management basics | `01_learning/04_network_management_basics.md` | planned |
| 05 | Transport protocol ISO 15765 | `01_learning/05_transport_protocol_iso_15765.md` | planned |

## In the Reference Package
- `NeoCanStack` (`neo_Can` for the M_CAN controller, CanIf, CanSM, CanNm, CanTrcv), `NeoComPtc` (CanTp), `NeoComServices` (Com, PduR, Nm).
- Package pages: [NeoCanStack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoComPtc](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoComServices](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
