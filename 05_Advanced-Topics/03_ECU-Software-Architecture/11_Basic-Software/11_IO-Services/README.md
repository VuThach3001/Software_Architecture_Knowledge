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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Io signal services | `01_learning/01_io_signal_services.md` | planned |
| 02 | Io diagnosis services | `01_learning/02_io_diagnosis_services.md` | planned |
| 03 | External io chips | `01_learning/03_external_io_chips.md` | planned |
| 04 | Device diagnosis | `01_learning/04_device_diagnosis.md` | planned |

## In the Reference Package
- `NeoIoSrv` (`neo_IoSig*`, `neo_IoDiag*`), `NeoIoExtDev` (external power-stage, supervisor and IO chips), `NeoDEDia` (device diagnosis).
- Package pages: [NeoIoSrv](../../18_Package-Atlas/13_IO-Services/), [NeoIoExtDev](../../18_Package-Atlas/13_IO-Services/), [NeoDEDia](../../18_Package-Atlas/13_IO-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
