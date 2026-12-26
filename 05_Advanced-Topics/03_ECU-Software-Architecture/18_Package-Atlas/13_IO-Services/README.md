# IO Services

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the IO Services cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoDEDia — Library functions that judge the electrical and range diagnosis of sensors and actuators and report to the fault checks.
- NeoIoExtDev — Drivers for external power-stage, supervisor and IO chips.
- NeoIoSrv — IO signal and IO diagnosis services between MCAL and device encapsulation.

## Map
```mermaid
flowchart TB
  DEV["Device layer<br/>asks by signal name"]
  DIA["NeoDEDia<br/>judges faults"]
  SRV["NeoIoSrv<br/>signal and diagnosis services"]
  EXT["NeoIoExtDev<br/>drivers for external chips"]
  MCAL["Mcal<br/>pins, converters, serial links"]
  CHIP["External chips"]
  DEV -->|"values"| SRV
  DEV -->|"its fault checks"| DIA
  DIA -->|"reads raw fault bits"| SRV
  SRV --> EXT
  SRV --> MCAL
  EXT --> MCAL
  MCAL --> CHIP
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class DEV app
  class DIA,SRV,EXT ecu
  class MCAL,CHIP mcal
```
*The arrows show who calls whom. `NeoIoSrv` is the hub: it reaches a pin through `Mcal` and a stage of another chip through `NeoIoExtDev`.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoDEDia — library functions that judge the diagnosis of a device](01_learning/01_NeoDEDia.md) · [practice](04_practice/01_NeoDEDia.toml) | `01_learning/01_NeoDEDia.md` | reviewed |
| 02 | [NeoIoExtDev — drivers for the chips around the microcontroller](01_learning/02_NeoIoExtDev.md) · [practice](04_practice/02_NeoIoExtDev.toml) | `01_learning/02_NeoIoExtDev.md` | reviewed |
| 03 | [NeoIoSrv — one name for every signal, whatever hardware is behind it](01_learning/03_NeoIoSrv.md) · [practice](04_practice/03_NeoIoSrv.toml) | `01_learning/03_NeoIoSrv.md` | reviewed |

### Which package do I open?

| Package | Holds | Open it for | Not here, but in |
|---|---|---|---|
| `NeoIoSrv` | Signal services `neo_IoSig…`, diagnosis services `neo_IoDiag…` | Which driver serves a signal, inversion, raw fault bits | Judgement of a fault: `NeoDEDia` |
| `NeoIoExtDev` | Drivers for external chips, sequencer modules, shared helpers, empty driver | Switching a stage, talking to a chip, test pulse | List of signals: `NeoConf/NeoIoSrv`; serial link: `Mcal` |
| `NeoDEDia` | Library functions for the diagnosis of devices | How raw bits become a report to a fault check, range checks | Settings of one device: its driver; fault memory: `NeoDSMBas` |

Two similar names in other clusters:

| Package or module | Difference |
|---|---|
| `NeoDELib` | Library of complete device parts for sensors and actuators. It *calls* `NeoDEDia` |
| `neo_IoMcu…` in `Mcal` | Drivers for pins and converters of the microcontroller. They are *called by* `NeoIoSrv` |

## In the Reference Package
- Layer: ecu-abstraction.
- `NeoDEDia`: 12 module folders; 19 c, 34 h, 19 xml.
- `NeoIoExtDev`: 18 module folders; 18 arxml, 235 c, 67 h, 184 java, 72 tpl, 3 xml.
- `NeoIoSrv`: 19 module folders; 18 arxml, 117 c, 77 h, 43 java, 46 tpl, 7 xml.
- Package pages: [NeoDEDia](01_learning/01_NeoDEDia.md), [NeoIoExtDev](01_learning/02_NeoIoExtDev.md), [NeoIoSrv](01_learning/03_NeoIoSrv.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
