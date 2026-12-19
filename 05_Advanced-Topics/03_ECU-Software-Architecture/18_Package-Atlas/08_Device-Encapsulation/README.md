# Device Encapsulation

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Device Encapsulation cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- AirSnsr — Device encapsulation of air-path sensors (pressure, temperature, mass flow).
- DALibEnhd — Extended helper library for device abstraction (to verify).
- DASrvLib — Service library used by device-abstraction packages (to verify).
- DELib — Common functions of device encapsulation: signal conversion, plausibility, substitute values (to verify).
- EGSDia — Diagnosis of exhaust-gas sensors (to verify).
- ElDev — Device encapsulation of electrical devices.
- ExhDvP — Device encapsulation of exhaust pressure sensors (to verify).
- ExhDvT — Device encapsulation of exhaust temperature sensors (to verify).
- FlDev — Device encapsulation of fuel-system sensors and actuators.
- HEGN — Device encapsulation of NOx or lambda sensors (to verify).
- Oil — Oil level, pressure and quality functions.
- PtDev — Device encapsulation of powertrain sensors and actuators.
- SCRDev — Device encapsulation of the urea dosing system.
- TDev — Device encapsulation of temperature sensors.
- ThDev — Device encapsulation of thermal-system actuators.
- VehDev — Device encapsulation of vehicle sensors and switches.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | AirSnsr | `01_learning/01_AirSnsr.md` | planned |
| 02 | DALibEnhd | `01_learning/02_DALibEnhd.md` | planned |
| 03 | DASrvLib | `01_learning/03_DASrvLib.md` | planned |
| 04 | DELib | `01_learning/04_DELib.md` | planned |
| 05 | EGSDia | `01_learning/05_EGSDia.md` | planned |
| 06 | ElDev | `01_learning/06_ElDev.md` | planned |
| 07 | ExhDvP | `01_learning/07_ExhDvP.md` | planned |
| 08 | ExhDvT | `01_learning/08_ExhDvT.md` | planned |
| 09 | FlDev | `01_learning/09_FlDev.md` | planned |
| 10 | HEGN | `01_learning/10_HEGN.md` | planned |
| 11 | Oil | `01_learning/11_Oil.md` | planned |
| 12 | PtDev | `01_learning/12_PtDev.md` | planned |
| 13 | SCRDev | `01_learning/13_SCRDev.md` | planned |
| 14 | TDev | `01_learning/14_TDev.md` | planned |
| 15 | ThDev | `01_learning/15_ThDev.md` | planned |
| 16 | VehDev | `01_learning/16_VehDev.md` | planned |

## In the Reference Package
- Layer: device-encapsulation.
- `AirSnsr`: 42 module folders; 3 arxml, 35 c, 31 h, 144 xml.
- `DALibEnhd`: 3 module folders; 2 arxml, 7 java, 3 tpl, 1 xml.
- `DASrvLib`: 22 module folders; 34 c, 36 h, 25 xml.
- `DELib`: 161 module folders; 230 arxml, 86 c, 184 h, 17 java, 7 tpl, 64 xml.
- `EGSDia`: 17 module folders; 16 c, 5 h, 72 xml.
- `ElDev`: 7 module folders; 4 c, 5 h, 17 xml.
- `ExhDvP`: 7 module folders; 4 c, 7 h, 24 xml.
- `ExhDvT`: 10 module folders; 8 c, 4 h, 31 xml.
- `FlDev`: 8 module folders; 5 c, 7 h, 30 xml.
- `HEGN`: 18 module folders; 2 arxml, 17 c, 4 h, 76 xml.
- `Oil`: 20 module folders; 1 arxml, 17 c, 6 h, 55 xml.
- `PtDev`: 7 module folders; 1 arxml, 4 c, 2 h, 21 xml.
- `SCRDev`: 14 module folders; 13 c, 4 h, 69 xml.
- `TDev`: 49 module folders; 42 c, 66 h, 208 xml.
- `ThDev`: 6 module folders; 1 arxml, 5 c, 22 xml.
- `VehDev`: 10 module folders; 6 c, 2 h, 32 xml.
- Package pages: [AirSnsr](./), [DALibEnhd](./), [DASrvLib](./), [DELib](./), [EGSDia](./), [ElDev](./), [ExhDvP](./), [ExhDvT](./), [FlDev](./), [HEGN](./), [Oil](./), [PtDev](./), [SCRDev](./), [TDev](./), [ThDev](./), [VehDev](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
