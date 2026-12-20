# Layered Architecture

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Why AUTOSAR exists and how its layered architecture separates application software from the hardware: layers, module groups and the interfaces between them.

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
  - `AUTOSAR_EXP_LayeredSoftwareArchitecture.pdf` — General (R19-11)
  - `AUTOSAR_RS_Features.pdf` — General (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Motivation: reuse, exchangeability, suppliers
- Layers: application, RTE, services, ECU abstraction, MCAL, complex drivers
- Module groups (stacks)
- Standardised, standardised AUTOSAR and abstract interfaces
- Classic versus Adaptive Platform
- Module types: driver, interface, handler, manager, library
- Layer interaction rules: no skipping two layers, no horizontal calls in the MCAL
- Conformance classes ICC1, ICC2, ICC3

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Why AUTOSAR exists](01_learning/01_why_autosar.md) · [practice](04_practice/01_why_autosar.toml) | `01_learning/01_why_autosar.md` | reviewed |
| 02 | [Layers and module groups](01_learning/02_layers_and_module_groups.md) · [practice](04_practice/02_layers_and_module_groups.toml) | `01_learning/02_layers_and_module_groups.md` | reviewed |
| 03 | [Standardized versus abstract interfaces](01_learning/03_standardized_vs_abstract_interfaces.md) · [practice](04_practice/03_standardized_vs_abstract_interfaces.toml) | `01_learning/03_standardized_vs_abstract_interfaces.md` | reviewed |
| 04 | [Classic versus Adaptive Platform](01_learning/04_classic_vs_adaptive.md) · [practice](04_practice/04_classic_vs_adaptive.toml) | `01_learning/04_classic_vs_adaptive.md` | reviewed |

## Map
```mermaid
flowchart LR
    N1["01 Why AUTOSAR exists"] --> N2["02 Layers and module groups"]
    N2 --> N3["03 Standardized versus abstract interfaces"]
    N1 --> N4["04 Classic versus Adaptive Platform"]
    N3 --> N4
    N2 -. "rules every module follows" .-> BSW["BSW General"]
    N2 -. "specific side" .-> LM["Layer map of all packages"]
```
*Start with why, then the layer picture, then what crosses each boundary; Classic vs Adaptive closes the topic.*

## In the Reference Package
- Package clusters of the reference package follow these layers; see `05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview`.
- Packages cut the layers by stack: `NeoCanStack` holds the CAN driver `neo_Can` (MCAL), `CanIf` and `CanTrcv` (ECU abstraction) and `CanSM`/`CanNm` (services).
- Service modules have both faces: C APIs in their packages and RTE headers (`Rte_NvM.h`, `Rte_Dem.h`, `Rte_Det.h` …) in `_neogen/neobuild/filegroup/includes/rtegen`.
- Classic only: static OS, generated RTE, signal-based CAN, FlexRay, LIN and SENT; Ethernet only in simulation stubs (XCP on Ethernet is switched off).

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
