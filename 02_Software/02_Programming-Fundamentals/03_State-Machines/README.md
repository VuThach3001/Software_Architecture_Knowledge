# State Machines

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package

## Overview
State machines run an ECU's life cycle and its buses: the ECU state machine, bus state machines and rule-based mode arbitration.

## Learning Resources
- 📘 Books:
  - [📘 Practical UML Statecharts in C/C++ by Miro Samek](https://www.amazon.sg/Practical-UML-Statecharts-Event-Driven-Programming/dp/0750687061)
- 🎞️ Videos:
  - [🎞️💎 State Machines (YouTube Playlist)](https://www.youtube.com/playlist?list=PLPW8O6W-1chxym7TgIPV9k5E8YJtSBToI)
  - [🎞️💎 Event-Driven Programming (YouTube Playlist)](https://www.youtube.com/playlist?list=PLPW8O6W-1chx8Y7Oq2gOE0NUPXmQxu2Wr)
  - [🎞️💎 Udemy - Embedded System Design using UML State Machines](https://www.udemy.com/course/embedded-system-design-using-uml-state-machines/)
- 📝 Articles:
  - [📝 Programming embedded systems the easy way – with state machines](https://www.embedded.com/programming-embedded-systems-the-easy-way-with-state-machines/)
  - [📝 “Input-Driven” vs. Event-Driven State Machines](https://www.state-machine.com/input-driven-vs-event-driven-state-machines)
  - [📝 State Machines for Event-Driven Systems](https://barrgroup.com/embedded-systems/how-to/state-machines-event-driven-systems)
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_ECUStateManager.pdf` — ModeManagement (R19-11)
  - `AUTOSAR_SWS_BSWModeManager.pdf` — ModeManagement (R19-11)
  - `AUTOSAR_SWS_CANStateManager.pdf` — Communication (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Mealy and Moore machines; table-driven implementations
- ECU states: startup, run, post-run, shutdown
- Bus state machines and bus-off recovery
- Rule-based mode arbitration

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | State machine basics | `01_learning/01_state_machine_basics.md` | planned |
| 02 | ECU state machine | `01_learning/02_ecu_state_machine.md` | planned |
| 03 | Bus state machines | `01_learning/03_bus_state_machines.md` | planned |
| 04 | Rule based mode arbitration | `01_learning/04_rule_based_mode_arbitration.md` | planned |

## In the Reference Package
- `NeoESM` contains EcuM; `NeoBSMM` contains BswM with its mode rules.
- `NeoCanStack/CanSM` handles CAN bus states and bus-off recovery; `NeoLinStack` and `NeoFrStack` have their own state managers.
- `NeoSysB` handles main relay and terminal 15 states.
- Package pages: [NeoESM](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoBSMM](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoCanStack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoSysB](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
