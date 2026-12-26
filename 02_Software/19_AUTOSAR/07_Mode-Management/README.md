# Mode Management

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
ECU state manager, BSW mode manager and communication manager, and the startup and shutdown sequence they implement.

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
  - `AUTOSAR_SWS_ECUStateManager.pdf` — ModeManagement (R19-11)
  - `AUTOSAR_SWS_BSWModeManager.pdf` — ModeManagement (R19-11)
  - `AUTOSAR_SWS_COMManager.pdf` — SystemServices (R19-11)
  - `AUTOSAR_EXP_ModeManagementGuide.pdf` — ModeManagement (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- ECU state manager (EcuM)
- BSW mode manager (BswM)
- Communication manager (ComM)
- Startup and shutdown sequence
- Phases, not modes: the flexible EcuM runs STARTUP, SHUTDOWN and SLEEP; in UP the BswM drives the ECU
- Wakeup sources: NONE, PENDING, VALIDATED, EXPIRED; shutdown targets OFF, SLEEP, RESET
- BswM rules over mode requests and indications; triggered or conditional action lists; immediate or deferred ports
- ComM: users, highest wins, FULL / SILENT / NO with sub-states, `CommunicationAllowed`, NM variants
- StartPreOS → StartOS → StartPostOS → UP (NvM_ReadAll, comm, RTE) → OffPreOS → ShutdownOS → OffPostOS

## Map

```mermaid
flowchart LR
    N1["ECU state manager"] --> N2["BSW mode manager"]
    N2 --> N3["Communication manager"]
    N1 --> N3
    N1 --> N4["Startup and shutdown sequence"]
    N2 --> N4
    N3 --> N4
    classDef svc fill:#e6d9ff,stroke:#7d5fb2
    class N1,N2,N3,N4 svc
```
*EcuM first (phases, wakeups, targets), then the BswM rule engine and ComM, which it controls; note 04 puts all three on one time line.*

![The ECU life cycle in nine steps, from reset to switch-off](01_learning/assets/04_startup_and_shutdown_sequence-ecu-life-cycle.svg)

*The animated overview of note 04: the EcuM opens and closes the life cycle, the BswM drives the UP phase.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [ECU state manager](01_learning/01_ecu_state_manager.md) · [practice](04_practice/01_ecu_state_manager.toml) | `01_learning/01_ecu_state_manager.md` | reviewed |
| 02 | [BSW mode manager](01_learning/02_bsw_mode_manager.md) · [practice](04_practice/02_bsw_mode_manager.toml) | `01_learning/02_bsw_mode_manager.md` | reviewed |
| 03 | [Communication manager](01_learning/03_communication_manager.md) · [practice](04_practice/03_communication_manager.toml) | `01_learning/03_communication_manager.md` | reviewed |
| 04 | [Startup and shutdown sequence](01_learning/04_startup_and_shutdown_sequence.md) · [practice](04_practice/04_startup_and_shutdown_sequence.toml) | `01_learning/04_startup_and_shutdown_sequence.md` | reviewed |

## In the Reference Package
- `NeoESM` (EcuM), `NeoBSMM` (BswM), `NeoComServices/ComM`.
- EcuM: multicore on six OS cores; `_neoout/EcuM_Cfg.h` holds the switches, wakeup sources, reset modes and shutdown causes.
- BswM: rules and action lists for communication (I-PDU groups, NM, LIN schedule, callouts), supplied by the packages that own a bus.
- ComM: one channel per bus, users requested by a project layer; `CommunicationAllowed` is set by an NM application process, not by the BswM.
- Start-up and shutdown differ from the standard: heavy init pre-OS, `NvM_WriteAll` in `EcuM_OnGoOffTwo`, no `ShutdownOS` (advanced unit 08, notes 07–11).
- Package pages: [NeoESM](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoBSMM](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoComServices](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
