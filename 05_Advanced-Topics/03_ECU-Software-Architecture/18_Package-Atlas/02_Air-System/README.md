# Air System

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Air System cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoAirMod — Model of the air path (masses, pressures and temperatures), interfaces to its values, and monitoring of the air path.
- NeoBstCtl — Closed-loop control of the boost pressure through the turbocharger actuator, and protection against noise in the charge-air path.
- NeoBstSet — Set point of the boost pressure: its building blocks, their schedule and the sizes of their maps.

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
| 01 | [NeoAirMod — the model of the air path](01_learning/01_NeoAirMod.md) · [practice](04_practice/01_NeoAirMod.toml) | `01_learning/01_NeoAirMod.md` | reviewed |
| 02 | [NeoBstCtl — control of the boost pressure](01_learning/02_NeoBstCtl.md) · [practice](04_practice/02_NeoBstCtl.toml) | `01_learning/02_NeoBstCtl.md` | reviewed |
| 03 | [NeoBstSet — the set point of the boost pressure](01_learning/03_NeoBstSet.md) · [practice](04_practice/03_NeoBstSet.toml) | `01_learning/03_NeoBstSet.md` | reviewed |

### Which package do I open?

| Package | Holds | Open it for | Not here, but in |
|---|---|---|---|
| `NeoAirMod` | Model of the air path, adapted values, monitoring | Where an air value without a sensor comes from | Measured values: `NeoAirSnsr`, `NeoTDev`; exhaust models: `NeoExhMod` |
| `NeoBstCtl` | Building blocks of the closed loop, protection against noise | The pressure does not follow its set point | The movement of an actuator: device functions, for example with `NeoDELib` |
| `NeoBstSet` | Description of the set-point blocks | The set point itself is wrong | The torque demand: `NeoEngDem` and `NeoCoEng` |

## In the Reference Package
- Layer: application.
- `NeoAirMod`: 11 module folders; 5 c, 14 h, 21 xml.
- `NeoBstCtl`: 6 module folders; 3 c, 9 h, 12 xml.
- `NeoBstSet`: 2 module folders; 2 h, 3 xml.
- Package pages: [NeoAirMod](01_learning/01_NeoAirMod.md), [NeoBstCtl](01_learning/02_NeoBstCtl.md), [NeoBstSet](01_learning/03_NeoBstSet.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
