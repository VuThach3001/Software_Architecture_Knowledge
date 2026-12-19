# Powertrain and Vehicle

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Powertrain and Vehicle cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- DrAs — Interface to driver-assistance requests such as cruise control (to verify).
- ElSS — Battery, alternator and electrical supply functions.
- FieDataMngt — Collects field data and statistics in the ECU (to verify).
- PwrTrn — Powertrain coordination with gearbox and clutch.
- SpdCtl — Idle and limiting-speed governors and vehicle speed limiting.
- ThS — Cooling and thermal management.
- VehC — Coordinates vehicle-level states and requests.
- VehM — Vehicle speed, acceleration and related quantities.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | DrAs | `01_learning/01_DrAs.md` | planned |
| 02 | ElSS | `01_learning/02_ElSS.md` | planned |
| 03 | FieDataMngt | `01_learning/03_FieDataMngt.md` | planned |
| 04 | PwrTrn | `01_learning/04_PwrTrn.md` | planned |
| 05 | SpdCtl | `01_learning/05_SpdCtl.md` | planned |
| 06 | ThS | `01_learning/06_ThS.md` | planned |
| 07 | VehC | `01_learning/07_VehC.md` | planned |
| 08 | VehM | `01_learning/08_VehM.md` | planned |

## In the Reference Package
- Layer: application.
- `DrAs`: 2 module folders; 1 c, 1 h, 5 xml.
- `ElSS`: 7 module folders; 5 c, 4 h, 21 xml.
- `FieDataMngt`: 18 module folders; 32 arxml, 171 c, 71 h, 2 java, 14 tpl, 7 xml.
- `PwrTrn`: 22 module folders; 15 c, 9 h, 67 xml.
- `SpdCtl`: 5 module folders; 4 c, 3 h, 18 xml.
- `ThS`: 5 module folders; 4 c, 1 h, 15 xml.
- `VehC`: 10 module folders; 6 c, 14 h, 31 xml.
- `VehM`: 7 module folders; 4 c, 3 h, 19 xml.
- Package pages: [DrAs](./), [ElSS](./), [FieDataMngt](./), [PwrTrn](./), [SpdCtl](./), [ThS](./), [VehC](./), [VehM](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
