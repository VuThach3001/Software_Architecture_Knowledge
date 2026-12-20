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
- NeoDrAs — Interface to driver-assistance requests such as cruise control (to verify).
- NeoElSS — Battery, alternator and electrical supply functions.
- NeoFieDataMngt — Collects field data and statistics in the ECU (to verify).
- NeoPwrTrn — Powertrain coordination with gearbox and clutch.
- NeoSpdCtl — Idle and limiting-speed governors and vehicle speed limiting.
- NeoThS — Cooling and thermal management.
- NeoVehC — Coordinates vehicle-level states and requests.
- NeoVehM — Vehicle speed, acceleration and related quantities.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoDrAs | `01_learning/01_NeoDrAs.md` | planned |
| 02 | NeoElSS | `01_learning/02_NeoElSS.md` | planned |
| 03 | NeoFieDataMngt | `01_learning/03_NeoFieDataMngt.md` | planned |
| 04 | NeoPwrTrn | `01_learning/04_NeoPwrTrn.md` | planned |
| 05 | NeoSpdCtl | `01_learning/05_NeoSpdCtl.md` | planned |
| 06 | NeoThS | `01_learning/06_NeoThS.md` | planned |
| 07 | NeoVehC | `01_learning/07_NeoVehC.md` | planned |
| 08 | NeoVehM | `01_learning/08_NeoVehM.md` | planned |

## In the Reference Package
- Layer: application.
- `NeoDrAs`: 2 module folders; 1 c, 1 h, 5 xml.
- `NeoElSS`: 7 module folders; 5 c, 4 h, 21 xml.
- `NeoFieDataMngt`: 18 module folders; 32 arxml, 171 c, 71 h, 2 java, 14 tpl, 7 xml.
- `NeoPwrTrn`: 22 module folders; 15 c, 9 h, 67 xml.
- `NeoSpdCtl`: 5 module folders; 4 c, 3 h, 18 xml.
- `NeoThS`: 5 module folders; 4 c, 1 h, 15 xml.
- `NeoVehC`: 10 module folders; 6 c, 14 h, 31 xml.
- `NeoVehM`: 7 module folders; 4 c, 3 h, 19 xml.
- Package pages: [NeoDrAs](./), [NeoElSS](./), [NeoFieDataMngt](./), [NeoPwrTrn](./), [NeoSpdCtl](./), [NeoThS](./), [NeoVehC](./), [NeoVehM](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
