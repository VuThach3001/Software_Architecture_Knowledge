# XCP

> 🟧 Recommended · Zone: Software ∩ Hardware · 🔗 Linked to the reference package · Added to the roadmap

## Overview
XCP measurement and calibration protocol: connection, upload and download, DAQ lists and stimulation.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_XCP.pdf` — Communication (R19-11)

## Key Concepts
- Master and slave, command packets (CTO) and data packets (DTO)
- CONNECT, upload and download, calibration pages
- DAQ lists: ODT, event channel, prescaler, time stamp
- STIM and bypass
- A2L file: from a name to an address

## Map
```mermaid
flowchart LR
  A["A2L file<br/>name to address"] --> C["Connect<br/>byte order, sizes"]
  C --> P["Single access<br/>upload, download"]
  C --> D["DAQ list<br/>signals and event"]
  D --> T["Decode DTOs<br/>time and values"]
  D --> S["STIM<br/>data back to the ECU"]
  classDef ext fill:#e0e0e0,color:#222222
  classDef svc fill:#e6d9ff,color:#302448
  class A ext
  class C,P,D,T,S svc
```
*Note 01 follows this path from the first command to the decoded value.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Commands, DAQ and STIM](01_learning/01_commands_daq_and_stim.md) · [practice](04_practice/01_commands_daq_and_stim.toml) | `01_learning/01_commands_daq_and_stim.md` | reviewed |

## In the Reference Package
- `NeoComPtc/Xcp`; the XCP part of the A2L is generated in the configuration output.
- Package pages: [NeoComPtc](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
