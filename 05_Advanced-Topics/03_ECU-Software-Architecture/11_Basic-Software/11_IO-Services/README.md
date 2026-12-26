# IO Services

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
IO services between drivers and device encapsulation: signal services, diagnosis services, external IO chips and device diagnosis.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_IOHardwareAbstraction.pdf` — IO (R19-11)

## Key Concepts
- IO signal services
- IO diagnosis services
- External IO chips
- Device diagnosis

## Map
```mermaid
flowchart TB
  A["01 · Signal services<br/>Which driver owns this output?"] --> C["03 · External IO chips<br/>How does the chip switch and measure?"]
  C --> B["02 · Diagnosis services<br/>What do the raw bits say?"]
  B --> D["04 · Device diagnosis<br/>Is it a confirmed fault?"]
  D -->|"switch off"| A
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef app fill:#cfe8ff,color:#152f43
  class A,B,C ecu
  class D app
```
*Follow one output around the loop: down to the chip, back up as fault bits, and down again as a switch-off request.*

## Notes
Each note has seven practice items in `04_practice/`.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [IO signal services](01_learning/01_io_signal_services.md) · [practice](04_practice/01_io_signal_services.toml) | `01_learning/01_io_signal_services.md` | reviewed |
| 02 | [IO diagnosis services](01_learning/02_io_diagnosis_services.md) · [practice](04_practice/02_io_diagnosis_services.toml) | `01_learning/02_io_diagnosis_services.md` | reviewed |
| 03 | [External IO chips](01_learning/03_external_io_chips.md) · [practice](04_practice/03_external_io_chips.toml) | `01_learning/03_external_io_chips.md` | reviewed |
| 04 | [Device diagnosis](01_learning/04_device_diagnosis.md) · [practice](04_practice/04_device_diagnosis.toml) | `01_learning/04_device_diagnosis.md` | reviewed |

## In the Reference Package
- `NeoIoSrv` (`neo_IoSig*`, `neo_IoDiag*`), `NeoIoExtDev` (external power-stage, supervisor and IO chips), `NeoDEDia` (device diagnosis).
- Package pages: [NeoIoSrv](../../18_Package-Atlas/13_IO-Services/), [NeoIoExtDev](../../18_Package-Atlas/13_IO-Services/), [NeoDEDia](../../18_Package-Atlas/13_IO-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
