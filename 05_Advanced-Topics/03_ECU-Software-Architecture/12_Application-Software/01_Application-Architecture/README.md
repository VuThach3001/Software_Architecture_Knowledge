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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Domain structure | `01_learning/01_domain_structure.md` | planned |
| 02 | Coordinators and torque path | `01_learning/02_coordinators_and_torque_path.md` | planned |
| 03 | Device encapsulation layer | `01_learning/03_device_encapsulation_layer.md` | planned |
| 04 | Application supervisor | `01_learning/04_application_supervisor.md` | planned |
| 05 | Customer shared software mechanism | `01_learning/05_customer_shared_software_mechanism.md` | planned |
| 06 | System variability switches | `01_learning/06_system_variability_switches.md` | planned |

## In the Reference Package
- Domains follow the reference architecture: combustion engine (air, combustion, exhaust, fuel, torque), powertrain, vehicle, device encapsulation.
- Customer replacements are selected per package by system constants in the shared-software packages (`SwS*`).
- Package pages: [NeoCoEng](../../18_Package-Atlas/05_Engine-and-Torque/), [NeoTCE](../../18_Package-Atlas/05_Engine-and-Torque/), [NeoDELib](../../18_Package-Atlas/08_Device-Encapsulation/), [NeoSysVar](../../18_Package-Atlas/01_Application-Supervisor/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
