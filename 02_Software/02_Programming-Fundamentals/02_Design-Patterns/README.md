# Design Patterns

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package

## Overview
Patterns that keep a software of more than a hundred packages maintainable: strict layering, callbacks and callouts, adapters and wrappers, generated configuration tables and port-based interfaces.

## Learning Resources
- 📘 Books:
  - [📘💎 Design Patterns for Embedded Systems in C - Bruce Powel Douglass](https://www.oreilly.com/library/view/design-patterns-for/9781856177078/)
  - [📘💎 Making Embedded Systems: Design Patterns for Great Software - Elecia White](https://www.oreilly.com/library/view/making-embedded-systems/9781449308889/)
- 🎞️ Videos:
- 📝 Articles:
  - [📝 Practical Design Patterns: Opaque Pointers and Objects in C](https://interrupt.memfault.com/blog/opaque-pointers)
- 🔗 Links:
  - [🎧💎 Making Embedded Systems: Design Patterns for Great Software - Elecia White (Audio Book)](https://www.audiobooks.com/audiobook/making-embedded-systems-design-patterns-for-great-software/814297)
  - [🔗 Design Patterns - Refactoring Guru](https://refactoring.guru/design-patterns)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_EXP_LayeredSoftwareArchitecture.pdf` — General (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Layering and abstraction
- Callbacks versus callouts
- Adapter and wrapper
- Configuration tables generated per project
- Ports and interfaces between components

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Layering and abstraction | `01_learning/01_layering_and_abstraction.md` | planned |
| 02 | Callbacks and callouts | `01_learning/02_callbacks_and_callouts.md` | planned |
| 03 | Adapter and wrapper | `01_learning/03_adapter_and_wrapper.md` | planned |
| 04 | Generated configuration tables | `01_learning/04_generated_configuration_tables.md` | planned |
| 05 | Port and interface pattern | `01_learning/05_port_and_interface_pattern.md` | planned |

## In the Reference Package
- Layering MCAL → ECU abstraction → services → RTE → application is mirrored by the package clusters.
- Adapters: the fault manager in `NeoDSMBas` is exposed through AUTOSAR Dem/FiM headers; legacy adapters live in `NeoSysA`.
- Every configurable module gets generated `*_Cfg.c/h`, `*_PBcfg.c` or `*_Lcfg.c` tables from the configuration process.
- Project callouts and scheduler headers are written by hand under `NeoConf/<Package>/<Module>/`.
- Package pages: [NeoDSMBas](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoSysA](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoConf](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/18_Software-and-Tool-Configuration/), [Rte](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/16_RTE/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
