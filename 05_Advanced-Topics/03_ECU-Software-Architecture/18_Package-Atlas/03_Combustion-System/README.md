# Combustion System

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Combustion System cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoCmbCtl — Cylinder pressure evaluation and closed-loop control, per cylinder, of the centre of combustion and the inner torque.
- NeoCmbEst — Cylinder pressure model for requested crank angles, and the centre of combustion estimated from the crankshaft speed.
- NeoGlwSys — Glow system for the cold start and the time after it: control part, and device part for the glow electronics.
- NeoLamAd — Interfaces for the fuel quantity correction, and the smoke limitation.
- NeoMisfDet — Misfire detection from the crankshaft speed for on-board diagnosis.
- NeoTWCor — Learns and corrects the tooth angle errors of the crankshaft wheel.

## How these packages are built
The packages of this cluster have a common form. The package pages describe only what is special.

| Subject | Usual form |
|---|---|
| Folder | One folder for each component. The prefix of the name shows the group |
| `__` folders | Shared headers and descriptions of a group or of the whole package |
| Code | Usually one `.c` file for each component. It is written by hand or generated from a function model on the PC of the developer |
| Headers | `_pub` for everybody, `_prot` for the package, `_priv` for the component, `_inf` for the list of imports, `_inl` for inline functions |
| Description | `*_neoparvar.xml`: variables, parameters, interfaces and processes |
| Configuration items | `*_confdata.xml`: what the component needs from others, such as a task or a place in the fault memory |
| Generated headers | `<component>_dat.h` with the data of a component, and `<group>_msg.h` with the messages of a group of components |
| Two times to choose | System constants select parts when the software is built. Calibration data is changed later, without a build |
| Schedule | A component names its processes. The project schedule in `NeoConf/NeoOsShell` puts them into tasks |
| AUTOSAR form | Components of the older kind, with messages and processes |

[Application architecture](../../12_Application-Software/01_Application-Architecture/README.md) and
[Description formats](../../04_Description-Formats/README.md) explain the general ideas.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoCmbCtl — cylinder pressure and closed-loop combustion control](01_learning/01_NeoCmbCtl.md) · [practice](04_practice/01_NeoCmbCtl.toml) | `01_learning/01_NeoCmbCtl.md` | reviewed |
| 02 | [NeoCmbEst — cylinder pressure and combustion centre from models](01_learning/02_NeoCmbEst.md) · [practice](04_practice/02_NeoCmbEst.toml) | `01_learning/02_NeoCmbEst.md` | reviewed |
| 03 | [NeoGlwSys — control and device part of the glow system](01_learning/03_NeoGlwSys.md) · [practice](04_practice/03_NeoGlwSys.toml) | `01_learning/03_NeoGlwSys.md` | reviewed |
| 04 | [NeoLamAd — fuel quantity correction and smoke limitation](01_learning/04_NeoLamAd.md) · [practice](04_practice/04_NeoLamAd.toml) | `01_learning/04_NeoLamAd.md` | reviewed |
| 05 | [NeoMisfDet — misfire detection for on-board diagnosis](01_learning/05_NeoMisfDet.md) · [practice](04_practice/05_NeoMisfDet.toml) | `01_learning/05_NeoMisfDet.md` | reviewed |
| 06 | [NeoTWCor — correction of the crankshaft wheel](01_learning/06_NeoTWCor.md) · [practice](04_practice/06_NeoTWCor.toml) | `01_learning/06_NeoTWCor.md` | reviewed |

### Which package do I open?

| Package | Holds | Open it for | Not here, but in |
|---|---|---|---|
| `NeoCmbCtl` | Pressure processing, control of centre and inner torque | A correction for a single cylinder | The injection itself: `NeoInjSys`, `NeoInjSet` |
| `NeoCmbEst` | Pressure model, estimated centre of combustion | A value that no sensor measures | The use of the values: `NeoInjHyd`, `NeoCmbCtl` |
| `NeoGlwSys` | Glow control and its device part | Glow phase, lamp, output signal | The start of the engine: `NeoEngStrt` |
| `NeoLamAd` | Fuel quantity correction, smoke limitation | The limit of fuel for the available air | The limit as a torque: `NeoEngDem`; the lambda signal: `NeoEGSPrepn` |
| `NeoMisfDet` | Misfire detection | The way from a misfire result to its fault report | The storage of the fault: `NeoDSMBas` |
| `NeoTWCor` | Tooth angle correction of the crankshaft wheel | The angle error of a tooth | The engine position: `NeoEpm` |

## In the Reference Package
- Layer: application.
- `NeoCmbCtl`: 45 module folders; 34 c, 87 h, 113 xml.
- `NeoCmbEst`: 10 module folders; 4 c, 11 h, 17 xml.
- `NeoGlwSys`: 8 module folders; 6 c, 32 h, 36 xml.
- `NeoLamAd`: 12 module folders; 6 c, 30 h, 29 xml.
- `NeoMisfDet`: 24 module folders; 22 c, 35 h, 84 xml.
- `NeoTWCor`: 6 module folders; 3 c, 9 h, 14 xml.
- Package pages: [NeoCmbCtl](01_learning/01_NeoCmbCtl.md), [NeoCmbEst](01_learning/02_NeoCmbEst.md), [NeoGlwSys](01_learning/03_NeoGlwSys.md), [NeoLamAd](01_learning/04_NeoLamAd.md), [NeoMisfDet](01_learning/05_NeoMisfDet.md), [NeoTWCor](01_learning/06_NeoTWCor.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
