# Software Components and VFB

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The application view: software components with ports and interfaces, connected on a virtual functional bus, with runnables triggered by events.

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
  - `AUTOSAR_EXP_VFB.pdf` — General (R19-11)
  - `AUTOSAR_TPS_SoftwareComponentTemplate.pdf` — MethodologyAndTemplates (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Virtual functional bus
- Component types (application, sensor/actuator, service, composition)
- Ports and interfaces
- Sender/receiver and client/server
- Mode, parameter, NV-data and trigger interfaces
- Data types: application, implementation, base
- Compositions and connectors
- Runnables and RTE events
- Inter-runnable variables and exclusive areas

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Virtual functional bus | `01_learning/01_virtual_functional_bus.md` | planned |
| 02 | Component types | `01_learning/02_component_types.md` | planned |
| 03 | Ports and interfaces | `01_learning/03_ports_and_interfaces.md` | planned |
| 04 | Sender receiver | `01_learning/04_sender_receiver.md` | planned |
| 05 | Client server | `01_learning/05_client_server.md` | planned |
| 06 | Mode parameter NV trigger interfaces | `01_learning/06_mode_parameter_nv_trigger_interfaces.md` | planned |
| 07 | Data types three levels | `01_learning/07_data_types_three_levels.md` | planned |
| 08 | Compositions and connectors | `01_learning/08_compositions_and_connectors.md` | planned |
| 09 | Runnables and events | `01_learning/09_runnables_and_events.md` | planned |
| 10 | Inter runnable variables and exclusive areas | `01_learning/10_inter_runnable_variables_and_exclusive_areas.md` | planned |

## In the Reference Package
- Native components are described in `*_SWCD.arxml`; legacy processes are wrapped as components with one runnable each (see `10_RTE-and-Legacy-Processes` in the ECU architecture).

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
