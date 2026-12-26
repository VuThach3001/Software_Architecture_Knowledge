# Customer Shared Software

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Customer Shared Software cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoSwSACust — Adapters between the supplier's application software and the shared software of the customer.
- NeoSwSACust_Secu — Security part of the customer-shared software, integrated by the supplier of the ECU.
- NeoSwSComVeh_Cust — Customer-specific part of the vehicle communication: mostly configuration values and signal mapping.
- NeoSwSEBCust — Software component of a third-party supplier for the customer, delivered as source code.
- NeoSwSITKCust — Software of a third-party supplier for the customer, delivered as source code with an AUTOSAR adapter.
- NeoSwSVectorCust — Modules of a third-party supplier for the customer, delivered as source code together with their configuration.
- NeoSwSCust — Prebuilt library of the customer with its descriptions, replacement switches and calibration data description.
- NeoSwSCust_SIL — Version of the shared software for the virtual ECU: archive for the PC and linker headers.
- NeoCmbEstCust — Application functions for one customer, kept as source code beside the platform package.
- NeoDevExlCust — Small components that connect functions of the customer with services of the supplier's software.

## Map
```mermaid
flowchart LR
  subgraph IN["Delivered from outside"]
    LIB["NeoSwSCust<br/>library"]
    SRC["NeoSwSEBCust, NeoSwSITKCust,<br/>NeoSwSVectorCust<br/>third-party source code"]
  end
  subgraph CON["Connection, by the supplier"]
    AD["NeoSwSACust<br/>adapters"]
    SEC["NeoSwSACust_Secu<br/>security part"]
    DEV["NeoDevExlCust<br/>services"]
    COM["NeoSwSComVeh_Cust<br/>communication part"]
  end
  CMB["NeoCmbEstCust<br/>functions as source code"]
  OWN["Software of the supplier"]
  SIL["NeoSwSCust_SIL<br/>for the virtual ECU"]
  LIB --> AD --> OWN
  LIB --> DEV --> OWN
  SRC -->|"RTE"| OWN
  SEC --> OWN
  COM --> OWN
  CMB --> OWN
  LIB -.->|"same content for the PC"| SIL
  classDef lib fill:#fff3b0,color:#3d3510
  classDef os fill:#e0e0e0,color:#222222
  classDef app fill:#cfe8ff,color:#152f43
  class LIB,SRC,SIL lib
  class AD,SEC,DEV,COM os
  class CMB,OWN app
```
*Yellow: delivered from outside. Grey: the parts that connect. Blue: software in the format of the supplier.*

### Why a customer brings its own software
This part is general practice. No file of the package states a reason. A vehicle manufacturer (here always `Cust`) can deliver parts of the ECU software itself or order them from a third company. Usual reasons:

- A function shall behave the same in several ECUs, independent of their supplier.
- The knowledge behind a function shall stay with the customer.
- A function belongs to a system of the vehicle that is larger than one ECU.

The result is still **one** binary. The supplier of the ECU stays the integrator. Which functions a customer delivers is project information and is not part of these pages.

### Three forms in the build

| Form | What the package holds | How it is connected | Example |
|---|---|---|---|
| Library | Object archive with descriptions | Adapters, system constants, linker | `NeoSwSCust` |
| Source code as AUTOSAR component | C code and ARXML | RTE generator | `NeoSwSEBCust`, `NeoSwSITKCust`, `NeoSwSVectorCust` |
| Source code in the format of the supplier | C code and XML | Data stage and schedule, like own code | `NeoCmbEstCust` |

Configuration alone is a fourth case: `NeoSwSComVeh_Cust` brings mostly values and mappings.

### The replacement switch
If a delivered function takes the place of an own one, the two must never both write the same signal. For the library one system constant for each signal answers who produces it:

1. The constant comes with the description of the library in `NeoSwSCust`.
2. The adapters in `NeoSwSACust` test it with `#if`. Only the needed direction is compiled.
3. The own producer has to be left out or bypassed, in general by a constant too.
4. The readers of the signal do not change.

The way of such a switch through the build is a topic of [Multicore and variants](../../14_Multicore-and-Variants/README.md).

### Who owns which file
The table shows the usual split. The files themselves do not prove it for every case, so ask the integrator of the project.

| File | Owner | A change is made by |
|---|---|---|
| Object archive, delivered C code, component description | The one who delivers it | A new delivery, not by hand |
| Interface description and system constants of the library | Customer, agreed with the supplier | A new delivery |
| Adapters and connections | Supplier | The integrator |
| Values, schedule and memory map in `NeoConf` | Supplier, for the project | The integrator |

If a delivered file has an error, report it to its owner. A correction in the workspace is lost with the next delivery.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoSwSACust](01_learning/01_NeoSwSACust.md) · [practice](04_practice/01_NeoSwSACust.toml) | `01_learning/01_NeoSwSACust.md` | reviewed |
| 02 | [NeoSwSACust_Secu](01_learning/02_NeoSwSACust_Secu.md) · [practice](04_practice/02_NeoSwSACust_Secu.toml) | `01_learning/02_NeoSwSACust_Secu.md` | reviewed |
| 03 | [NeoSwSComVeh_Cust](01_learning/03_NeoSwSComVeh_Cust.md) · [practice](04_practice/03_NeoSwSComVeh_Cust.toml) | `01_learning/03_NeoSwSComVeh_Cust.md` | reviewed |
| 04 | [NeoSwSEBCust](01_learning/04_NeoSwSEBCust.md) · [practice](04_practice/04_NeoSwSEBCust.toml) | `01_learning/04_NeoSwSEBCust.md` | reviewed |
| 05 | [NeoSwSITKCust](01_learning/05_NeoSwSITKCust.md) · [practice](04_practice/05_NeoSwSITKCust.toml) | `01_learning/05_NeoSwSITKCust.md` | reviewed |
| 06 | [NeoSwSVectorCust](01_learning/06_NeoSwSVectorCust.md) · [practice](04_practice/06_NeoSwSVectorCust.toml) | `01_learning/06_NeoSwSVectorCust.md` | reviewed |
| 07 | [NeoSwSCust](01_learning/07_NeoSwSCust.md) · [practice](04_practice/07_NeoSwSCust.toml) | `01_learning/07_NeoSwSCust.md` | reviewed |
| 08 | [NeoSwSCust_SIL](01_learning/08_NeoSwSCust_SIL.md) · [practice](04_practice/08_NeoSwSCust_SIL.toml) | `01_learning/08_NeoSwSCust_SIL.md` | reviewed |
| 09 | [NeoCmbEstCust](01_learning/09_NeoCmbEstCust.md) · [practice](04_practice/09_NeoCmbEstCust.toml) | `01_learning/09_NeoCmbEstCust.md` | reviewed |
| 10 | [NeoDevExlCust](01_learning/10_NeoDevExlCust.md) · [practice](04_practice/10_NeoDevExlCust.toml) | `01_learning/10_NeoDevExlCust.md` | reviewed |

### Which package do I open?

| Package | Holds | Open it for | Not here but in |
|---|---|---|---|
| `NeoSwSACust` | Adapters | A value with a wrong unit, or one that does not arrive | The switch itself: `NeoSwSCust` |
| `NeoSwSACust_Secu` | Security part | Nothing without the security expert of the project | Adapters for the application: `NeoSwSACust` |
| `NeoSwSComVeh_Cust` | Values and mapping | A communication value that is not in `NeoConf` | Normal signals: `NeoComVeh` |
| `NeoSwSEBCust` | Third-party source code | Ports of the delivered component | – |
| `NeoSwSITKCust` | Third-party source code and its AUTOSAR adapter | Ports: the adapter folder | – |
| `NeoSwSVectorCust` | Third-party modules with their configuration | A setting that is not in `_neoout` | – |
| `NeoSwSCust` | Library and descriptions | Who produces a signal, what a delivery contains | Conversion: `NeoSwSACust` |
| `NeoSwSCust_SIL` | Archive for the PC | A link error in the virtual ECU | Descriptions: `NeoSwSCust` |
| `NeoCmbEstCust` | Functions as source code | The function itself | Platform functions: `NeoCmbEst` |
| `NeoDevExlCust` | Connections to services | A result that does not reach a service | Plain values: `NeoSwSACust` |

## In the Reference Package
- Layer: customer.
- `NeoSwSACust`: 119 module folders; 3 arxml, 119 c, 26 h, 290 xml.
- `NeoSwSACust_Secu`: 3 module folders; 3 arxml, 3 c, 4 h, 2 xml.
- `NeoSwSComVeh_Cust`: 3 module folders; 11 arxml, 1 c, 3 h.
- `NeoSwSEBCust`: 1 module folders; 4 arxml, 40 c, 45 h.
- `NeoSwSITKCust`: 2 module folders; 6 arxml, 13 c, 32 h.
- `NeoSwSVectorCust`: 2 module folders; 3 arxml, 7 c, 18 h.
- `NeoSwSCust`: 7 module folders; 4 arxml, 1 c, 2 h, 7 xml.
- `NeoSwSCust_SIL`: 1 module folders; 2 h.
- `NeoCmbEstCust`: 6 module folders; 4 c, 1 h, 17 xml.
- `NeoDevExlCust`: 3 module folders; 1 arxml, 2 c, 1 h, 4 xml.
- Package pages: [NeoSwSACust](01_learning/01_NeoSwSACust.md), [NeoSwSACust_Secu](01_learning/02_NeoSwSACust_Secu.md), [NeoSwSComVeh_Cust](01_learning/03_NeoSwSComVeh_Cust.md), [NeoSwSEBCust](01_learning/04_NeoSwSEBCust.md), [NeoSwSITKCust](01_learning/05_NeoSwSITKCust.md), [NeoSwSVectorCust](01_learning/06_NeoSwSVectorCust.md), [NeoSwSCust](01_learning/07_NeoSwSCust.md), [NeoSwSCust_SIL](01_learning/08_NeoSwSCust_SIL.md), [NeoCmbEstCust](01_learning/09_NeoCmbEstCust.md), [NeoDevExlCust](01_learning/10_NeoDevExlCust.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
