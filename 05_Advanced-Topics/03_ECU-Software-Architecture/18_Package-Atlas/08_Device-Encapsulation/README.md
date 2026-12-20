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
- NeoAirSnsr — Device encapsulation of air-path sensors (pressure, temperature, mass flow).
- NeoDALibEnhd — Extended helper library for device abstraction (to verify).
- NeoDASrvLib — Service library used by device-abstraction packages (to verify).
- NeoDELib — Common functions of device encapsulation: signal conversion, plausibility, substitute values (to verify).
- NeoEGSDia — Diagnosis of exhaust-gas sensors (to verify).
- NeoElDev — Device encapsulation of electrical devices.
- NeoExhDvP — Device encapsulation of exhaust pressure sensors (to verify).
- NeoExhDvT — Device encapsulation of exhaust temperature sensors (to verify).
- NeoFlDev — Device encapsulation of fuel-system sensors and actuators.
- NeoHEGN — Device encapsulation of NOx or lambda sensors (to verify).
- NeoOil — Oil level, pressure and quality functions.
- NeoPtDev — Device encapsulation of powertrain sensors and actuators.
- NeoSCRDev — Device encapsulation of the urea dosing system.
- NeoTDev — Device encapsulation of temperature sensors.
- NeoThDev — Device encapsulation of thermal-system actuators.
- NeoVehDev — Device encapsulation of vehicle sensors and switches.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoAirSnsr | `01_learning/01_NeoAirSnsr.md` | planned |
| 02 | NeoDALibEnhd | `01_learning/02_NeoDALibEnhd.md` | planned |
| 03 | NeoDASrvLib | `01_learning/03_NeoDASrvLib.md` | planned |
| 04 | NeoDELib | `01_learning/04_NeoDELib.md` | planned |
| 05 | NeoEGSDia | `01_learning/05_NeoEGSDia.md` | planned |
| 06 | NeoElDev | `01_learning/06_NeoElDev.md` | planned |
| 07 | NeoExhDvP | `01_learning/07_NeoExhDvP.md` | planned |
| 08 | NeoExhDvT | `01_learning/08_NeoExhDvT.md` | planned |
| 09 | NeoFlDev | `01_learning/09_NeoFlDev.md` | planned |
| 10 | NeoHEGN | `01_learning/10_NeoHEGN.md` | planned |
| 11 | NeoOil | `01_learning/11_NeoOil.md` | planned |
| 12 | NeoPtDev | `01_learning/12_NeoPtDev.md` | planned |
| 13 | NeoSCRDev | `01_learning/13_NeoSCRDev.md` | planned |
| 14 | NeoTDev | `01_learning/14_NeoTDev.md` | planned |
| 15 | NeoThDev | `01_learning/15_NeoThDev.md` | planned |
| 16 | NeoVehDev | `01_learning/16_NeoVehDev.md` | planned |

## In the Reference Package
- Layer: device-encapsulation.
- `NeoAirSnsr`: 42 module folders; 3 arxml, 35 c, 31 h, 144 xml.
- `NeoDALibEnhd`: 3 module folders; 2 arxml, 7 java, 3 tpl, 1 xml.
- `NeoDASrvLib`: 22 module folders; 34 c, 36 h, 25 xml.
- `NeoDELib`: 161 module folders; 230 arxml, 86 c, 184 h, 17 java, 7 tpl, 64 xml.
- `NeoEGSDia`: 17 module folders; 16 c, 5 h, 72 xml.
- `NeoElDev`: 7 module folders; 4 c, 5 h, 17 xml.
- `NeoExhDvP`: 7 module folders; 4 c, 7 h, 24 xml.
- `NeoExhDvT`: 10 module folders; 8 c, 4 h, 31 xml.
- `NeoFlDev`: 8 module folders; 5 c, 7 h, 30 xml.
- `NeoHEGN`: 18 module folders; 2 arxml, 17 c, 4 h, 76 xml.
- `NeoOil`: 20 module folders; 1 arxml, 17 c, 6 h, 55 xml.
- `NeoPtDev`: 7 module folders; 1 arxml, 4 c, 2 h, 21 xml.
- `NeoSCRDev`: 14 module folders; 13 c, 4 h, 69 xml.
- `NeoTDev`: 49 module folders; 42 c, 66 h, 208 xml.
- `NeoThDev`: 6 module folders; 1 arxml, 5 c, 22 xml.
- `NeoVehDev`: 10 module folders; 6 c, 2 h, 32 xml.
- Package pages: [NeoAirSnsr](./), [NeoDALibEnhd](./), [NeoDASrvLib](./), [NeoDELib](./), [NeoEGSDia](./), [NeoElDev](./), [NeoExhDvP](./), [NeoExhDvT](./), [NeoFlDev](./), [NeoHEGN](./), [NeoOil](./), [NeoPtDev](./), [NeoSCRDev](./), [NeoTDev](./), [NeoThDev](./), [NeoVehDev](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
