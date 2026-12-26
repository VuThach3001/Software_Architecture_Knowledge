# Fuel System

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Fuel System cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoFlSply — Low-pressure fuel supply, and the sensors, actuator drivers and service tests of the high-pressure side; also fuel data and consumption.
- NeoInjCor — Cylinder balancing: corrections of the fuel quantity for each cylinder, found from the engine speed.
- NeoInjHyd — Hydraulic models of the injectors: from fuel quantity to injection duration, and the hand-over to the injector driver.
- NeoInjSet — Set points of the injection: the pattern, and base values with corrections for each kind of injection.
- NeoInjSys — Turns fuel demand and set points into the final quantity and start of each injection, and adds up the quantities.

## The common pattern
Four packages turn a fuel demand into an injection, and one supplies the fuel. Each package answers one question, and the
answer is the input of the next one.

```mermaid
flowchart LR
  TQM["NeoTME<br/>how much fuel?"] --> PLAN["NeoInjSys<br/>quantity and start<br/>of each injection"]
  SET["NeoInjSet<br/>which injections?"] --> PLAN
  PLAN --> DUR["NeoInjHyd<br/>how long?"]
  BAL["NeoInjCor<br/>equal cylinders"] --> DUR
  SUP["NeoFlSply<br/>pressure and<br/>fuel data"] --> DUR
  DUR --> DRV["NeoInjVlv<br/>injector driver"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  class TQM,PLAN,SET,DUR,BAL,SUP app
  class DRV cdd
```
*The torque model and the driver belong to other clusters. Everything between them is in this one.*

What the packages have in common:

| Subject | Usual form |
|---|---|
| Code | One `.c` file for each component folder. It is written by hand or generated from a graphical function model on the PC of the developer |
| Description | `*_neoparvar.xml` with variables, parameters, interfaces and processes, and XML files for configuration items and faults |
| Headers | Sorted by visibility: `_pub` for all packages, `_prot` for the own package, `_priv` for the component itself. An `_inf` header collects what the component imports |
| `__` folders | Shared headers and data, in some packages also a generator |
| Axis point folders | Axis points that several maps share |
| Configuration | System constants select parts when the software is built. Calibration data holds maps and times. Only `NeoInjHyd` has a folder in `NeoConf`, some others have configuration files in their component folders |
| Scheduling | Time-based or **engine-synchronous**: the crankshaft position starts the task, not a clock. The entries are in the schedule file of `NeoConf/NeoOsShell` |
| AUTOSAR form | Application components of the older kind, with messages and processes |

### Folder prefix and package are not the same
The prefix of a folder can be the name of another package. In this cluster it happens often, so check the package first:

| Folder | Looks like | Belongs to |
|---|---|---|
| `NeoInjVlv_CalcET`, `NeoInjVlv_ProgInj` and others | The driver package `NeoInjVlv` | `NeoInjHyd` |
| `NeoInjSys_Co`, `NeoInjSys_CorLib` | `NeoInjSys` | `NeoInjSet` |
| `NeoInjCrv_MI1Set`, `NeoInjCrv_MI1Cor` | One group with `NeoInjCrv_MI1` | `NeoInjSet` |
| `NeoInjCrv_MI1` | One group with `NeoInjCrv_MI1Set` | `NeoInjSys` |
| `NeoFBC_...` | A package of its own | `NeoInjCor` |

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoFlSply — fuel supply from the tank side to the rail sensor](01_learning/01_NeoFlSply.md) · [practice](04_practice/01_NeoFlSply.toml) | `01_learning/01_NeoFlSply.md` | reviewed |
| 02 | [NeoInjCor — the same work from each cylinder](01_learning/02_NeoInjCor.md) · [practice](04_practice/02_NeoInjCor.toml) | `01_learning/02_NeoInjCor.md` | reviewed |
| 03 | [NeoInjHyd — from fuel quantity to injection duration](01_learning/03_NeoInjHyd.md) · [practice](04_practice/03_NeoInjHyd.toml) | `01_learning/03_NeoInjHyd.md` | reviewed |
| 04 | [NeoInjSet — the wishes for each kind of injection](01_learning/04_NeoInjSet.md) · [practice](04_practice/04_NeoInjSet.toml) | `01_learning/04_NeoInjSet.md` | reviewed |
| 05 | [NeoInjSys — the final quantity and start of each injection](01_learning/05_NeoInjSys.md) · [practice](04_practice/05_NeoInjSys.toml) | `01_learning/05_NeoInjSys.md` | reviewed |

### Which package do I open?

| Package | Holds | Open it for | Not here, but in |
|---|---|---|---|
| `NeoFlSply` | Fuel supply, pressure values, fuel data | Fuel pressure and temperature, density, consumption | Fuel level: `NeoFlDev` |
| `NeoInjCor` | Cylinder balancing | Corrections that differ from cylinder to cylinder because of the engine speed | Values of one injector: `NeoInjHyd`; environment: `NeoInjSet` |
| `NeoInjHyd` | Quantity to duration | Injection duration, injector values, pressure waves | Interrupts and output stage: `NeoInjVlv` |
| `NeoInjSet` | Pattern and set points | "Which injections are wanted, and when?" | Final quantity and start: `NeoInjSys` |
| `NeoInjSys` | Final plan of each injection | Total quantity, final start of an injection | Fuel demand: `NeoTME`; duration: `NeoInjHyd` |

## In the Reference Package
- Layer: application.
- `NeoFlSply`: 44 module folders; 4 arxml, 34 c, 82 h, 147 xml.
- `NeoInjCor`: 8 module folders; 4 c, 13 h, 18 xml.
- `NeoInjHyd`: 29 module folders; 25 c, 65 h, 92 xml.
- `NeoInjSet`: 24 module folders; 21 c, 32 h, 62 xml.
- `NeoInjSys`: 21 module folders; 15 c, 51 h, 74 xml.
- Package pages: [NeoFlSply](01_learning/01_NeoFlSply.md), [NeoInjCor](01_learning/02_NeoInjCor.md), [NeoInjHyd](01_learning/03_NeoInjHyd.md), [NeoInjSet](01_learning/04_NeoInjSet.md), [NeoInjSys](01_learning/05_NeoInjSys.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
