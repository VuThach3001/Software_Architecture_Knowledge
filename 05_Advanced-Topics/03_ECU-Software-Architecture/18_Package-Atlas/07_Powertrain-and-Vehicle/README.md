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
- NeoDrAs — Provides the road inclination for the application.
- NeoElSS — Generator torque, idle speed wish and energy management of the electrical supply.
- NeoFieDataMngt — Collects and stores statistics about the use of the product.
- NeoPwrTrn — Powertrain information for the engine software: operating mode, desired speed, torque ratio, gear and shift state, grip, and start functions.
- NeoSpdCtl — Desired engine speeds at idle and at the upper end, and the proportional part of the idle governor.
- NeoThS — Thermal information and thermal coordination, for example for start-stop.
- NeoVehC — Vehicle-wide data such as total distance, run-in distance and a common actuator activation state.
- NeoVehM — Desired wheel torque, engine load value and coordination of special vehicle modes.

## The common pattern
The packages of this cluster are functions of the product, not devices. Most of them answer one question for the rest of the
software: which gear is engaged, how fast shall the engine idle, how far has the vehicle travelled? A page of this atlas is a map.
It says where the answer is formed and who reads it. It does not explain how a product controls something.

```mermaid
flowchart LR
  NET["Other control units"] --> COM["NeoComVeh:<br/>received signals"]
  COM --> CMP["Component of<br/>this cluster"]
  DEV["Device packages:<br/>measured values"] --> CMP
  CMP -->|"one name, one unit,<br/>one meaning"| USE["Many functions of<br/>the application"]
  CMP -->|"results of checks"| DSM["Fault management"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  class CMP,USE app
  class NET,COM,DEV,DSM ecu
```
*A component gives a value one owner. The readers do not see whether the value was calculated here or received.*

In many vehicles the powertrain functions are shared between several control units. A value can be calculated in this ECU, or it
can arrive as a message. The component in the middle hides the difference: it checks the status of the signal, can use a substitute
value, and publishes the result under a fixed name.

What most components have in common:

| Subject | Usual form |
|---|---|
| Code | One `.c` file for each folder, in most cases generated from a function model on the PC of the developer |
| Description | `*_neoparvar.xml` with variables, parameters, interfaces and processes |
| Configuration items | XML files that name, for example, the faults of a component |
| `__` folders | Shared headers and descriptions of the package or of one group |
| Variability | System constants select parts when the software is built. Calibration data adapts the rest. A folder in `NeoConf` is the exception |
| Build results | A data header and a message header for each component or group, in `_neogen` |
| Scheduling | One or more cyclic processes, often with one for the initialisation. The entries are in the schedule file of `NeoConf/NeoOsShell` |
| AUTOSAR form | Application components of the older kind, with messages and processes |

`NeoFieDataMngt` is the exception. Most of it has the form of AUTOSAR software components, with a configuration and generators.

How to read a component: open the description file first and look at its inputs and outputs. Then look for the readers of the output.
Open the C file last, because generated code is hard to read from top to bottom.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoDrAs — the slope of the road for the application](01_learning/01_NeoDrAs.md) · [practice](04_practice/01_NeoDrAs.toml) | `01_learning/01_NeoDrAs.md` | reviewed |
| 02 | [NeoElSS — the electrical supply as a system](01_learning/02_NeoElSS.md) · [practice](04_practice/02_NeoElSS.toml) | `01_learning/02_NeoElSS.md` | reviewed |
| 03 | [NeoFieDataMngt — statistics about the use of the product](01_learning/03_NeoFieDataMngt.md) · [practice](04_practice/03_NeoFieDataMngt.toml) | `01_learning/03_NeoFieDataMngt.md` | reviewed |
| 04 | [NeoPwrTrn — what the engine software knows about the powertrain](01_learning/04_NeoPwrTrn.md) · [practice](04_practice/04_NeoPwrTrn.toml) | `01_learning/04_NeoPwrTrn.md` | reviewed |
| 05 | [NeoSpdCtl — desired engine speeds and a part of the governor](01_learning/05_NeoSpdCtl.md) · [practice](04_practice/05_NeoSpdCtl.toml) | `01_learning/05_NeoSpdCtl.md` | reviewed |
| 06 | [NeoThS — thermal information for other functions](01_learning/06_NeoThS.md) · [practice](04_practice/06_NeoThS.toml) | `01_learning/06_NeoThS.md` | reviewed |
| 07 | [NeoVehC — data that belongs to the whole vehicle](01_learning/07_NeoVehC.md) · [practice](04_practice/07_NeoVehC.toml) | `01_learning/07_NeoVehC.md` | reviewed |
| 08 | [NeoVehM — wheel torque, engine load and special modes](01_learning/08_NeoVehM.md) · [practice](04_practice/08_NeoVehM.toml) | `01_learning/08_NeoVehM.md` | reviewed |

### Which package do I open?

| Package | Holds | Open it for | Not here, but in |
|---|---|---|---|
| `NeoDrAs` | Slope of the road | The inclination as the application sees it | The signal: `NeoComVeh`; vehicle speed: `NeoVehDev` |
| `NeoElSS` | Generator torque, wishes of the electrical supply, energy management | How much torque the generator takes | Battery voltage: `NeoElDev` |
| `NeoFieDataMngt` | Framework for statistics about the use of the product | Structure and generators of the framework | Fault memory: `NeoDSMBas` |
| `NeoPwrTrn` | Operating mode, desired speed, torque ratio, gear, grip, start functions | "Which gear?", "Is the engine connected to the wheels?" | Engine start: `NeoEngStrt`; the starter as a device: `NeoPtDev` |
| `NeoSpdCtl` | Desired engine speeds, proportional part of the idle governor | "How fast shall the engine idle?" | Actual engine speed: `NeoEpm`; torque: `NeoTCE` |
| `NeoThS` | Thermal answer for start-stop, coolant temperature of the system | A thermal reason in the start-stop function | Thermal devices such as a fan: `NeoThDev`; temperatures: `NeoTDev` |
| `NeoVehC` | Total distance, run-in, common activation state, display values | A value that belongs to the whole vehicle | Special modes: `NeoVehM` |
| `NeoVehM` | Desired wheel torque, engine load value, special modes | A special mode of the vehicle | Vehicle speed: `NeoVehDev`; torque ratio: `NeoPwrTrn` |

Three names in this cluster promise something else than they hold. `NeoSpdCtl` is about the engine and not about the vehicle,
`NeoVehM` has no vehicle speed, and `NeoVehC` provides data more than it coordinates.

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
- Package pages: [NeoDrAs](01_learning/01_NeoDrAs.md), [NeoElSS](01_learning/02_NeoElSS.md), [NeoFieDataMngt](01_learning/03_NeoFieDataMngt.md), [NeoPwrTrn](01_learning/04_NeoPwrTrn.md), [NeoSpdCtl](01_learning/05_NeoSpdCtl.md), [NeoThS](01_learning/06_NeoThS.md), [NeoVehC](01_learning/07_NeoVehC.md), [NeoVehM](01_learning/08_NeoVehM.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
