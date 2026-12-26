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
  - `AUTOSAR_SWS_RTE.pdf` — runnable activation and shared data (R19-11)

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

## Map
```mermaid
flowchart TB
  A["01 · Virtual functional bus"] --> B["02 · Component types"]
  B --> C["03 · Ports and interfaces"]
  C --> D["04 · Sender–receiver<br/>communication"]
  C --> E["05 · Client–server<br/>communication"]
  C --> F["06 · Mode, parameter,<br/>NV-data and trigger interfaces"]
  D --> G["07 · Three levels of data types"]
  E --> G
  F --> G
  C --> H["08 · Compositions<br/>and connectors"]
  B --> I["09 · Runnables and events"]
  I --> J["10 · Inter-runnable variables<br/>and exclusive areas"]
  classDef app fill:#cfe8ff,color:#142d46
  classDef rte fill:#ffe4b3,color:#442b00
  class A,B,C,D,E,F,G,H app
  class I,J rte
```
*Follow the ports to study communication between components. Follow the runnables to study work and shared state inside a component.*

## Notes
Each note has three exercises and three flashcards in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Virtual functional bus](01_learning/01_virtual_functional_bus.md) · [practice](04_practice/01_virtual_functional_bus.toml) | `01_learning/01_virtual_functional_bus.md` | reviewed |
| 02 | [Component types](01_learning/02_component_types.md) · [practice](04_practice/02_component_types.toml) | `01_learning/02_component_types.md` | reviewed |
| 03 | [Ports and interfaces](01_learning/03_ports_and_interfaces.md) · [practice](04_practice/03_ports_and_interfaces.toml) | `01_learning/03_ports_and_interfaces.md` | reviewed |
| 04 | [Sender–receiver communication](01_learning/04_sender_receiver.md) · [practice](04_practice/04_sender_receiver.toml) | `01_learning/04_sender_receiver.md` | reviewed |
| 05 | [Client–server communication](01_learning/05_client_server.md) · [practice](04_practice/05_client_server.toml) | `01_learning/05_client_server.md` | reviewed |
| 06 | [Mode, parameter, NV-data and trigger interfaces](01_learning/06_mode_parameter_nv_trigger_interfaces.md) · [practice](04_practice/06_mode_parameter_nv_trigger_interfaces.toml) | `01_learning/06_mode_parameter_nv_trigger_interfaces.md` | reviewed |
| 07 | [Three levels of data types](01_learning/07_data_types_three_levels.md) · [practice](04_practice/07_data_types_three_levels.toml) | `01_learning/07_data_types_three_levels.md` | reviewed |
| 08 | [Compositions and connectors](01_learning/08_compositions_and_connectors.md) · [practice](04_practice/08_compositions_and_connectors.toml) | `01_learning/08_compositions_and_connectors.md` | reviewed |
| 09 | [Runnables and events](01_learning/09_runnables_and_events.md) · [practice](04_practice/09_runnables_and_events.toml) | `01_learning/09_runnables_and_events.md` | reviewed |
| 10 | [Inter-runnable variables and exclusive areas](01_learning/10_inter_runnable_variables_and_exclusive_areas.md) · [practice](04_practice/10_inter_runnable_variables_and_exclusive_areas.toml) | `01_learning/10_inter_runnable_variables_and_exclusive_areas.md` | reviewed |

## In the Reference Package
- Native components have descriptions in `*_SWCD.arxml`. A generated wrapper for legacy processes can contain several runnables. See [processes wrapped as runnables](../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/09_processes_wrapped_as_runnables.md) and [task mapping in the RTE](../04_RTE/01_learning/04_task_mapping_of_runnables.md).

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
