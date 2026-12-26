# Application Architecture

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
How the application layer is organised: domains, coordinators and the torque path, the device-encapsulation layer, the application supervisor, the customer-shared software mechanism and variability switches.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Domain structure
- Coordinators and the torque path
- Device-encapsulation layer
- Application supervisor
- Customer-shared software mechanism
- System variability switches

## Map
```mermaid
flowchart TB
  A["01 · Domain structure<br/>Who does what?"] --> B["02 · Coordinators and torque path<br/>How does a demand become set points?"]
  A --> C["03 · Device encapsulation<br/>Where do the values come from?"]
  A --> D["04 · Application supervisor<br/>What do all domains share?"]
  B --> E["05 · Customer shared software<br/>How does foreign code fit in?"]
  C --> F["06 · Variability switches<br/>Which parts are built?"]
  D --> F
  E --> F
  F --> G["The seven function topics<br/>of the application"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef os fill:#e0e0e0,color:#222222
  class A,B,C,G app
  class D,E,F os
```
*Start with note 01. Notes 02 and 03 follow the data. Notes 04 to 06 give the rules that every other application topic uses.*

## Notes
Cornell notes in `01_learning/`. Each note has seven or eight practice items in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Domain structure](01_learning/01_domain_structure.md) · [practice](04_practice/01_domain_structure.toml) | `01_learning/01_domain_structure.md` | reviewed |
| 02 | [Coordinators and torque path](01_learning/02_coordinators_and_torque_path.md) · [practice](04_practice/02_coordinators_and_torque_path.toml) | `01_learning/02_coordinators_and_torque_path.md` | reviewed |
| 03 | [Device encapsulation layer](01_learning/03_device_encapsulation_layer.md) · [practice](04_practice/03_device_encapsulation_layer.toml) | `01_learning/03_device_encapsulation_layer.md` | reviewed |
| 04 | [Application supervisor](01_learning/04_application_supervisor.md) · [practice](04_practice/04_application_supervisor.toml) | `01_learning/04_application_supervisor.md` | reviewed |
| 05 | [Customer shared software mechanism](01_learning/05_customer_shared_software_mechanism.md) · [practice](04_practice/05_customer_shared_software_mechanism.toml) | `01_learning/05_customer_shared_software_mechanism.md` | reviewed |
| 06 | [System variability switches](01_learning/06_system_variability_switches.md) · [practice](04_practice/06_system_variability_switches.toml) | `01_learning/06_system_variability_switches.md` | reviewed |

## In the Reference Package
- Six domain clusters with 42 packages use one device encapsulation cluster with 16 packages. A supervisor cluster with 5 packages serves all of them. Note 01 shows how to count the data links between clusters in your own project.
- The torque path has a slow lead value for the air and a fast set value for the fuel (note 02).
- An exchange with customer functions can be decided for each signal at build time. Adapters translate names and scaling (note 05).
- Conditions on system constants are evaluated by the data stage, the RTE generator and the preprocessor (note 06).
- Package pages: [NeoCoEng](../../18_Package-Atlas/05_Engine-and-Torque/), [NeoTCE](../../18_Package-Atlas/05_Engine-and-Torque/), [NeoDELib](../../18_Package-Atlas/08_Device-Encapsulation/), [NeoSysVar](../../18_Package-Atlas/01_Application-Supervisor/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
